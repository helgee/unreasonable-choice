//! A small spacecraft "system simulator" built with NeXosim, with Lox doing
//! the flight dynamics.
//!
//! ```text
//!                 tick (periodic)
//!                      │
//!               ┌──────▼──────┐   state    ┌────────────────┐  link   ┌───────┐
//!               │  Dynamics   ├───────────►│ GroundStation… ├────────►│       │
//!               │ (Lox J2,    │            │ (Lox az/el,    │         │  OBC  │──► storage
//!               │  ITRF, Sun) │            │  lox-comms)    │         │       │
//!               └──────┬──────┘            └────────────────┘         └─┬──▲──┘
//!                      │ sunlit                                  load   │  │ soc
//!                      │            ┌─────────┐◄────────────────────────┘  │
//!                      └───────────►│  Power  ├────────────────────────────┘──► soc
//!                                   └─────────┘
//! ```
//!
//! NeXosim's `MonotonicTime` counts TAI seconds since 1970-01-01T00:00:00 TAI,
//! so mapping it onto a Lox `Time<Tai>` is exact: no leap seconds involved.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use nexosim::model::{Context, Model, schedulable};
use nexosim::ports::{
    EventQueueReader, EventSinkReader, EventSlotReader, EventSource, Output, SinkState,
    event_queue, event_slot,
};
use nexosim::simulation::{EventId, Mailbox, SimInit, Simulation};
use nexosim::time::MonotonicTime;

use lox_space::analysis::visibility::line_of_sight;
use lox_space::bodies::Earth;
use lox_space::comms::utils::free_space_path_loss;
use lox_space::core::coords::LonLatAlt;
use lox_space::core::units::Distance;
use lox_space::core::units::literals::{DistanceLiterals, FrequencyLiterals};
use lox_space::earth::ephemeris::apparent_sun_position;
use lox_space::frames::{Icrf, Itrf, providers::DefaultRotationProvider};
use lox_space::orbits::ground::EllipsoidLocation;
use lox_space::orbits::propagators::{Propagator, j2::J2Propagator};
use lox_space::orbits::sso::SsoBuilder;
use lox_space::time::Time;
use lox_space::time::TimeDelta;
use lox_space::time::calendar_dates::UNIX_EPOCH;
use lox_space::time::time_scales::{Tai, Tdb};
use lox_space::time::utc::Utc;
use lox_space::time::utc::transformations::ToUtc;

const EARTH_RADIUS_M: f64 = 6_371_008.8;

// ---------------------------------------------------------------------------
// Time mapping: NeXosim <-> Lox
// ---------------------------------------------------------------------------

fn tai_epoch_1970() -> Time<Tai> {
    Time::from_delta(Tai, UNIX_EPOCH)
}

/// NeXosim simulation time -> Lox TAI time (exact).
pub fn to_lox(t: MonotonicTime) -> Time<Tai> {
    let dt = TimeDelta::new(t.as_secs(), t.subsec_nanos() as i64 * 1_000_000_000);
    tai_epoch_1970() + dt
}

/// Lox TAI time -> NeXosim simulation time (nanosecond resolution).
pub fn to_nexosim(t: Time<Tai>) -> MonotonicTime {
    let dt = t - tai_epoch_1970();
    let nanos = (dt.attoseconds() / 1_000_000_000) as u32;
    MonotonicTime::new(dt.seconds(), nanos).expect("time in range")
}

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

/// Spacecraft state broadcast by [`Dynamics`] at every tick.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SatState {
    /// Earth-fixed (ITRF) position [m].
    pub itrf: [f64; 3],
    /// Inertial (ICRF) position [m].
    pub icrf: [f64; 3],
    /// Geodetic longitude, latitude [deg] and altitude [m].
    pub lon: f64,
    pub lat: f64,
    pub alt: f64,
    /// Whether the spacecraft is in sunlight (cylindrical shadow model).
    pub sunlit: bool,
    /// Unit vector towards the Sun in ITRF (for rendering the terminator).
    pub sun_itrf: [f64; 3],
}

/// Link status reported by a [`GroundStation`] at every tick.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkStatus {
    pub station: String,
    pub elevation_deg: f64,
    pub range_km: f64,
    /// Free-space path loss computed with `lox-comms` [dB].
    pub fspl_db: f64,
    /// Carrier-to-noise density [dBHz].
    pub c_n0_dbhz: f64,
    /// Achievable downlink rate [Mbit/s], 0 when not in contact.
    pub rate_mbps: f64,
    pub in_contact: bool,
}

/// Discrete events for the log.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEvent {
    pub time: String,
    pub source: String,
    pub message: String,
    pub kind: String,
}

fn log(cx_time: MonotonicTime, source: &str, kind: &str, message: String) -> LogEvent {
    LogEvent {
        time: to_lox(cx_time).to_utc().to_string(),
        source: source.to_string(),
        message,
        kind: kind.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Dynamics: Lox J2 propagation, frame transformation, eclipse
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
pub struct Dynamics {
    pub state: Output<SatState>,
    pub sunlit: Output<bool>,
    pub log: Output<LogEvent>,
    /// The Lox propagator is part of the serialisable model state (Lox `serde`
    /// feature), so NeXosim save/restore covers the flight dynamics too.
    propagator: J2Propagator<Earth, Icrf>,
    ltan: (u8, u8),
    step_s: f64,
    was_sunlit: Option<bool>,
}

fn sso_propagator(epoch: Time<Tai>, altitude_km: f64, ltan: (u8, u8)) -> Result<J2Propagator<Earth, Icrf>, String> {
    let orbit = SsoBuilder::new()
        .with_time(epoch.into_dynamic())
        .with_altitude(altitude_km.km())
        .with_ltan(ltan.0, ltan.1)
        .build()
        .map_err(|e| e.to_string())?;
    J2Propagator::try_new(orbit).map_err(|e| e.to_string())
}

#[Model]
impl Dynamics {
    pub fn new(epoch: Time<Tai>, altitude_km: f64, ltan: (u8, u8), step_s: f64) -> Result<Self, String> {
        Ok(Self {
            state: Output::default(),
            sunlit: Output::default(),
            log: Output::default(),
            propagator: sso_propagator(epoch, altitude_km, ltan)?,
            ltan,
            step_s,
            was_sunlit: None,
        })
    }

    #[nexosim(init)]
    async fn init(&mut self, cx: &Context<Self>) {
        self.tick((), cx).await;
        let step = Duration::from_secs_f64(self.step_s);
        cx.schedule_periodic_event(step, step, schedulable!(Self::tick), ())
            .unwrap();
    }

    /// Change the orbit altitude (re-plans the orbit from the current epoch).
    pub async fn set_altitude(&mut self, altitude_km: f64, cx: &Context<Self>) {
        let msg = match sso_propagator(to_lox(cx.time()), altitude_km, self.ltan) {
            Ok(p) => {
                self.propagator = p;
                format!("orbit re-planned at {altitude_km:.0} km")
            }
            Err(e) => format!("manoeuvre rejected: {e}"),
        };
        self.log.send(log(cx.time(), "dynamics", "info", msg)).await;
    }

    #[nexosim(schedulable)]
    async fn tick(&mut self, _: (), cx: &Context<Self>) {
        let prop = &self.propagator;
        let t = to_lox(cx.time());

        // Lox: propagate, rotate to the Earth-fixed frame, convert to geodetic.
        let icrf = prop.state_at(t.into_dynamic()).expect("propagation");
        let itrf = icrf
            .try_to_frame(Itrf, &DefaultRotationProvider)
            .expect("rotation");
        let loc = itrf.to_ellipsoid_location().expect("geodetic");

        // Lox: analytical Sun + line of sight through the Earth.
        let sun = apparent_sun_position(t.to_scale(Tdb));
        let r = icrf.position();
        let sunlit = line_of_sight(EARTH_RADIUS_M.m(), r, sun).to_radians() > 0.0;
        let sun_itrf = lox_space::orbits::CartesianOrbit::new(
            lox_space::core::coords::Cartesian::from_vecs(sun, lox_space::core::glam::DVec3::ZERO),
            t.into_dynamic(),
            Earth,
            Icrf,
        )
        .try_to_frame(Itrf, &DefaultRotationProvider)
        .expect("rotation")
        .position()
        .normalize();

        if self.was_sunlit != Some(sunlit) {
            if self.was_sunlit.is_some() {
                let msg = if sunlit { "eclipse exit" } else { "eclipse entry" };
                self.log.send(log(cx.time(), "dynamics", "eclipse", msg.into())).await;
            }
            self.was_sunlit = Some(sunlit);
            self.sunlit.send(sunlit).await;
        }

        let p = itrf.position();
        self.state
            .send(SatState {
                itrf: [p.x, p.y, p.z],
                icrf: [r.x, r.y, r.z],
                lon: loc.longitude().to_degrees(),
                lat: loc.latitude().to_degrees(),
                alt: loc.altitude().to_meters(),
                sunlit,
                sun_itrf: sun_itrf.to_array(),
            })
            .await;
    }
}

// ---------------------------------------------------------------------------
// Ground station: Lox topocentric observables + lox-comms path loss
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
pub struct GroundStation {
    pub link: Output<LinkStatus>,
    pub log: Output<LogEvent>,
    name: String,
    location: EllipsoidLocation<Itrf>,
    min_elevation_deg: f64,
    enabled: bool,
    in_contact: bool,
}

#[Model]
impl GroundStation {
    /// X-band downlink, lumped link parameters.
    const FREQUENCY_GHZ: f64 = 8.2;
    const EIRP_DBW: f64 = 7.0;
    const G_OVER_T_DBK: f64 = 32.0;
    const LOSSES_DB: f64 = 3.0;
    const EB_N0_REQ_DB: f64 = 4.5;
    const MARGIN_DB: f64 = 3.0;
    const MAX_RATE_MBPS: f64 = 800.0;

    pub fn new(name: &str, lon_deg: f64, lat_deg: f64, alt_m: f64, min_elevation_deg: f64) -> Result<Self, String> {
        let coords = LonLatAlt::from_degrees(lon_deg, lat_deg, alt_m).map_err(|e| e.to_string())?;
        Ok(Self {
            link: Output::default(),
            log: Output::default(),
            name: name.to_string(),
            location: EllipsoidLocation::new(coords, Itrf),
            min_elevation_deg,
            enabled: true,
            in_contact: false,
        })
    }

    /// Operator action: take the station offline / bring it back.
    pub async fn set_enabled(&mut self, enabled: bool, cx: &Context<Self>) {
        self.enabled = enabled;
        let msg = if enabled { "station back online" } else { "station OFFLINE" };
        self.log.send(log(cx.time(), &self.name, "fault", msg.into())).await;
    }

    pub async fn state_in(&mut self, state: SatState, cx: &Context<Self>) {
        let sat = lox_space::orbits::CartesianOrbit::new(
            lox_space::core::coords::Cartesian::from_vecs(
                lox_space::core::glam::DVec3::from_array(state.itrf),
                lox_space::core::glam::DVec3::ZERO,
            ),
            Time::default(),
            Earth,
            Itrf,
        );
        let obs = self.location.observables(sat);
        let elevation_deg = obs.elevation().to_degrees();
        let range: Distance = obs.range();

        // lox-comms: free-space path loss for the current slant range.
        let fspl = free_space_path_loss(range, Self::FREQUENCY_GHZ.ghz()).to_decibels();
        let c_n0 = Self::EIRP_DBW + Self::G_OVER_T_DBK - fspl - Self::LOSSES_DB + 228.6;

        let visible = elevation_deg >= self.min_elevation_deg;
        let in_contact = visible && self.enabled;
        let rate_mbps = if in_contact {
            let rate_db = c_n0 - Self::EB_N0_REQ_DB - Self::MARGIN_DB;
            (10f64.powf(rate_db / 10.0) / 1e6).min(Self::MAX_RATE_MBPS)
        } else {
            0.0
        };

        if in_contact != self.in_contact {
            let msg = if in_contact {
                format!("AOS (el {elevation_deg:.1}°, {:.0} km)", range.to_kilometers())
            } else {
                "LOS".to_string()
            };
            let kind = if in_contact { "aos" } else { "los" };
            self.log.send(log(cx.time(), &self.name, kind, msg)).await;
            self.in_contact = in_contact;
        }

        self.link
            .send(LinkStatus {
                station: self.name.clone(),
                elevation_deg,
                range_km: range.to_kilometers(),
                fspl_db: fspl,
                c_n0_dbhz: c_n0,
                rate_mbps,
                in_contact,
            })
            .await;
    }
}

// ---------------------------------------------------------------------------
// Power subsystem: solar array + battery, integrated between events
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
pub struct Power {
    pub soc: Output<f64>,
    pub log: Output<LogEvent>,
    capacity_wh: f64,
    energy_wh: f64,
    array_w: f64,
    array_health: f64,
    load_w: f64,
    sunlit: bool,
    last: Option<MonotonicTime>,
}

#[Model]
impl Power {
    pub fn new(capacity_wh: f64, array_w: f64) -> Self {
        Self {
            soc: Output::default(),
            log: Output::default(),
            capacity_wh,
            energy_wh: capacity_wh * 0.8,
            array_w,
            array_health: 1.0,
            load_w: 0.0,
            sunlit: true,
            last: None,
        }
    }

    /// Integrates the battery energy up to the current time.
    async fn integrate(&mut self, cx: &Context<Self>) {
        let now = cx.time();
        if let Some(last) = self.last {
            let dt_h = (to_lox(now) - to_lox(last)).as_seconds_f64() / 3600.0;
            let generated = if self.sunlit { self.array_w * self.array_health } else { 0.0 };
            self.energy_wh = (self.energy_wh + (generated - self.load_w) * dt_h).clamp(0.0, self.capacity_wh);
        }
        self.last = Some(now);
    }

    pub async fn sunlit_in(&mut self, sunlit: bool, cx: &Context<Self>) {
        self.integrate(cx).await;
        self.sunlit = sunlit;
    }

    pub async fn load_in(&mut self, load_w: f64, cx: &Context<Self>) {
        self.integrate(cx).await;
        self.load_w = load_w;
    }

    /// Fault injection: fraction of the solar array that still works.
    pub async fn set_array_health(&mut self, health: f64, cx: &Context<Self>) {
        self.integrate(cx).await;
        self.array_health = health.clamp(0.0, 1.0);
        self.log
            .send(log(cx.time(), "power", "fault", format!("solar array at {:.0} %", health * 100.0)))
            .await;
    }

    /// Periodic housekeeping so the SoC is integrated even without events.
    pub async fn tick(&mut self, _: SatState, cx: &Context<Self>) {
        self.integrate(cx).await;
        // Publishing only here (not on every input) avoids a zero-delay
        // Power <-> OBC feedback loop via soc -> load -> soc.
        self.soc.send(self.energy_wh / self.capacity_wh).await;
    }
}

// ---------------------------------------------------------------------------
// On-board computer: payload scheduling + mass memory
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
pub struct Obc {
    pub storage: Output<f64>,
    pub load: Output<f64>,
    pub imaging: Output<bool>,
    pub log: Output<LogEvent>,
    capacity_gbit: f64,
    stored_gbit: f64,
    payload_rate_mbps: f64,
    links: BTreeMap<String, f64>,
    soc: f64,
    sunlit: bool,
    imaging_on: bool,
    safe_mode: bool,
    load_w: f64,
    last: Option<MonotonicTime>,
}

#[Model]
impl Obc {
    const BUS_LOAD_W: f64 = 60.0;
    const PAYLOAD_LOAD_W: f64 = 90.0;
    const TX_LOAD_W: f64 = 40.0;
    const SAFE_MODE_SOC: f64 = 0.3;
    const RECOVER_SOC: f64 = 0.5;

    pub fn new(capacity_gbit: f64, payload_rate_mbps: f64) -> Self {
        Self {
            storage: Output::default(),
            load: Output::default(),
            imaging: Output::default(),
            log: Output::default(),
            capacity_gbit,
            stored_gbit: 0.0,
            payload_rate_mbps,
            links: BTreeMap::new(),
            soc: 1.0,
            sunlit: true,
            imaging_on: false,
            safe_mode: false,
            load_w: Self::BUS_LOAD_W,
            last: None,
        }
    }

    #[nexosim(init)]
    async fn init(&mut self, _: &Context<Self>) {
        self.load.send(Self::BUS_LOAD_W).await;
    }

    fn downlink_mbps(&self) -> f64 {
        self.links.values().sum()
    }

    /// Integrates the mass memory up to now, then re-evaluates the payload
    /// and power modes.
    async fn update(&mut self, cx: &Context<Self>) {
        let now = cx.time();
        if let Some(last) = self.last {
            let dt = (to_lox(now) - to_lox(last)).as_seconds_f64();
            let rate_in = if self.imaging_on { self.payload_rate_mbps } else { 0.0 };
            let rate_out = self.downlink_mbps();
            self.stored_gbit =
                (self.stored_gbit + (rate_in - rate_out) * dt / 1000.0).clamp(0.0, self.capacity_gbit);
        }
        self.last = Some(now);

        // Simple FDIR: drop to safe mode on low battery, recover with hysteresis.
        if !self.safe_mode && self.soc < Self::SAFE_MODE_SOC {
            self.safe_mode = true;
            self.log
                .send(log(now, "obc", "fault", format!("SAFE MODE (SoC {:.0} %)", self.soc * 100.0)))
                .await;
        } else if self.safe_mode && self.soc > Self::RECOVER_SOC {
            self.safe_mode = false;
            self.log.send(log(now, "obc", "info", "nominal mode resumed".into())).await;
        }

        // Image in daylight while there is room and power.
        let imaging = !self.safe_mode && self.sunlit && self.stored_gbit < self.capacity_gbit;
        if imaging != self.imaging_on {
            self.imaging_on = imaging;
            self.imaging.send(imaging).await;
        }

        let downlinking = self.downlink_mbps() > 0.0 && self.stored_gbit > 0.0;
        let load = Self::BUS_LOAD_W
            + if self.imaging_on { Self::PAYLOAD_LOAD_W } else { 0.0 }
            + if downlinking { Self::TX_LOAD_W } else { 0.0 };
        if load != self.load_w {
            self.load_w = load;
            self.load.send(load).await;
        }
        self.storage.send(self.stored_gbit).await;
    }

    pub async fn link_in(&mut self, link: LinkStatus, cx: &Context<Self>) {
        self.update(cx).await;
        let rate = if self.safe_mode { 0.0 } else { link.rate_mbps };
        self.links.insert(link.station, rate);
    }

    pub async fn soc_in(&mut self, soc: f64, cx: &Context<Self>) {
        self.soc = soc;
        self.update(cx).await;
    }

    pub async fn sunlit_in(&mut self, sunlit: bool, cx: &Context<Self>) {
        self.update(cx).await;
        self.sunlit = sunlit;
    }
}

// ---------------------------------------------------------------------------
// Bench assembly + JS handle
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchConfig {
    pub start_utc: String,
    pub altitude_km: f64,
    pub ltan_hours: u8,
    pub ltan_minutes: u8,
    pub step_s: f64,
    pub stations: Vec<StationConfig>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationConfig {
    pub name: String,
    pub lon: f64,
    pub lat: f64,
    pub alt: f64,
    pub min_elevation: f64,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub utc: String,
    pub tai: String,
    pub tdb: String,
    pub sat: Option<SatState>,
    pub soc: f64,
    pub storage_gbit: f64,
    pub imaging: bool,
    pub load_w: f64,
    pub links: Vec<LinkStatus>,
    pub events: Vec<LogEvent>,
}

#[wasm_bindgen]
pub struct Bench {
    simu: Simulation,
    sat: EventSlotReader<SatState>,
    soc: EventSlotReader<f64>,
    storage: EventSlotReader<f64>,
    imaging: EventSlotReader<bool>,
    load: EventSlotReader<f64>,
    links: EventQueueReader<LinkStatus>,
    events: EventQueueReader<LogEvent>,
    station_enabled: Vec<EventId<bool>>,
    array_health: EventId<f64>,
    altitude: EventId<f64>,
    last: Snapshot,
    link_state: BTreeMap<String, LinkStatus>,
}

#[wasm_bindgen]
impl Bench {
    /// Builds and initialises the bench from a JS config object.
    #[wasm_bindgen(constructor)]
    pub fn new(config: JsValue) -> Result<Bench, JsValue> {
        let cfg: BenchConfig = serde_wasm_bindgen::from_value(config)?;
        Self::build(cfg).map_err(|e| JsValue::from_str(&e))
    }

    /// Advances simulation time by `dt_s` seconds and returns a snapshot.
    pub fn advance(&mut self, dt_s: f64) -> Result<JsValue, JsValue> {
        self.simu
            .step_until(Duration::from_secs_f64(dt_s))
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.collect();
        serde_wasm_bindgen::to_value(&self.last).map_err(Into::into)
    }

    /// Takes a ground station offline (fault injection) or back online.
    #[wasm_bindgen(js_name = setStationEnabled)]
    pub fn set_station_enabled(&mut self, index: usize, enabled: bool) -> Result<(), JsValue> {
        let id = *self.station_enabled.get(index).ok_or("no such station")?;
        self.simu
            .process_event(&id, enabled)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Degrades the solar array (fault injection), 0..1.
    #[wasm_bindgen(js_name = setArrayHealth)]
    pub fn set_array_health(&mut self, health: f64) -> Result<(), JsValue> {
        self.simu
            .process_event(&self.array_health, health)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Manoeuvre: re-plan the orbit at a new altitude.
    #[wasm_bindgen(js_name = setAltitude)]
    pub fn set_altitude(&mut self, altitude_km: f64) -> Result<(), JsValue> {
        self.simu
            .process_event(&self.altitude, altitude_km)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

impl Bench {
    pub fn build(cfg: BenchConfig) -> Result<Bench, String> {
        let utc: Utc = cfg.start_utc.parse().map_err(|e: lox_space::time::utc::UtcError| e.to_string())?;
        let t0 = to_nexosim(utc.to_time());

        // Models.
        let mut dynamics = Dynamics::new(utc.to_time(), cfg.altitude_km, (cfg.ltan_hours, cfg.ltan_minutes), cfg.step_s)?;
        let mut power = Power::new(400.0, 220.0);
        let mut obc = Obc::new(64.0, 20.0);
        let mut stations: Vec<GroundStation> = cfg
            .stations
            .iter()
            .map(|s| GroundStation::new(&s.name, s.lon, s.lat, s.alt, s.min_elevation))
            .collect::<Result<_, _>>()?;

        // Mailboxes.
        let dynamics_mbox = Mailbox::new();
        let power_mbox = Mailbox::new();
        let obc_mbox = Mailbox::new();
        let station_mboxes: Vec<Mailbox<GroundStation>> = stations.iter().map(|_| Mailbox::new()).collect();

        // Connections.
        for (gs, mbox) in stations.iter_mut().zip(&station_mboxes) {
            dynamics.state.connect(GroundStation::state_in, mbox);
            gs.link.connect(Obc::link_in, &obc_mbox);
        }
        dynamics.state.connect(Power::tick, &power_mbox);
        dynamics.sunlit.connect(Power::sunlit_in, &power_mbox);
        dynamics.sunlit.connect(Obc::sunlit_in, &obc_mbox);
        power.soc.connect(Obc::soc_in, &obc_mbox);
        obc.load.connect(Power::load_in, &power_mbox);

        // Sinks.
        let (sat_w, sat) = event_slot(SinkState::Enabled);
        let (soc_w, soc) = event_slot(SinkState::Enabled);
        let (storage_w, storage) = event_slot(SinkState::Enabled);
        let (imaging_w, imaging) = event_slot(SinkState::Enabled);
        let (load_w, load) = event_slot(SinkState::Enabled);
        let (links_w, links) = event_queue(SinkState::Enabled);
        let (events_w, events) = event_queue(SinkState::Enabled);
        dynamics.state.connect_sink(sat_w);
        power.soc.connect_sink(soc_w);
        obc.storage.connect_sink(storage_w);
        obc.imaging.connect_sink(imaging_w);
        obc.load.connect_sink(load_w);
        dynamics.log.connect_sink(events_w.clone());
        power.log.connect_sink(events_w.clone());
        obc.log.connect_sink(events_w.clone());
        for gs in stations.iter_mut() {
            gs.link.connect_sink(links_w.clone());
            gs.log.connect_sink(events_w.clone());
        }

        // Endpoints.
        let mut bench = SimInit::new();
        let station_enabled = station_mboxes
            .iter()
            .map(|mbox| {
                EventSource::new()
                    .connect(GroundStation::set_enabled, mbox)
                    .register(&mut bench)
            })
            .collect();
        let array_health = EventSource::new()
            .connect(Power::set_array_health, &power_mbox)
            .register(&mut bench);
        let altitude = EventSource::new()
            .connect(Dynamics::set_altitude, &dynamics_mbox)
            .register(&mut bench);

        // Assembly.
        bench = bench
            .add_model(dynamics, dynamics_mbox, "dynamics")
            .add_model(power, power_mbox, "power")
            .add_model(obc, obc_mbox, "obc");
        for ((gs, mbox), s) in stations.into_iter().zip(station_mboxes).zip(&cfg.stations) {
            bench = bench.add_model(gs, mbox, &s.name);
        }
        let simu = bench.init(t0).map_err(|e| e.to_string())?;

        let mut b = Bench {
            simu,
            sat,
            soc,
            storage,
            imaging,
            load,
            links,
            events,
            station_enabled,
            array_health,
            altitude,
            last: Snapshot::default(),
            link_state: BTreeMap::new(),
        };
        b.collect();
        Ok(b)
    }

    fn collect(&mut self) {
        let t = to_lox(self.simu.time());
        self.last.utc = t.to_utc().to_string();
        self.last.tai = t.to_string();
        self.last.tdb = t.to_scale(Tdb).to_string();
        if let Some(s) = self.sat.try_read() {
            self.last.sat = Some(s);
        }
        if let Some(v) = self.soc.try_read() {
            self.last.soc = v;
        }
        if let Some(v) = self.storage.try_read() {
            self.last.storage_gbit = v;
        }
        if let Some(v) = self.imaging.try_read() {
            self.last.imaging = v;
        }
        if let Some(v) = self.load.try_read() {
            self.last.load_w = v;
        }
        while let Some(l) = self.links.try_read() {
            self.link_state.insert(l.station.clone(), l);
        }
        self.last.links = self.link_state.values().cloned().collect();
        self.last.events.clear();
        while let Some(e) = self.events.try_read() {
            self.last.events.push(e);
        }
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.last
    }

    pub fn advance_native(&mut self, dt_s: f64) {
        self.simu.step_until(Duration::from_secs_f64(dt_s)).unwrap();
        self.collect();
    }
}

/// Unit vector towards the Sun in ICRF at the given UTC instant (ISO 8601).
#[wasm_bindgen(js_name = sunDirection)]
pub fn sun_direction(utc_iso: &str) -> Result<Vec<f64>, JsValue> {
    let utc: Utc = utc_iso
        .parse()
        .map_err(|e: lox_space::time::utc::UtcError| JsValue::from_str(&e.to_string()))?;
    let t: Time<Tai> = utc.to_time();
    Ok(apparent_sun_position(t.to_scale(Tdb)).normalize().to_array().to_vec())
}
