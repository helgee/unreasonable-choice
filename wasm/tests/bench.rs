use talk_wasm::sim::{Bench, BenchConfig, StationConfig};

fn station(name: &str, lon: f64, lat: f64) -> StationConfig {
    StationConfig { name: name.into(), lon, lat, alt: 0.0, min_elevation: 5.0 }
}

pub fn config() -> BenchConfig {
    BenchConfig {
        start_utc: "2026-12-10T09:00:00Z".into(),
        altitude_km: 550.0,
        ltan_hours: 10,
        ltan_minutes: 30,
        step_s: 10.0,
        stations: vec![
            station("Svalbard", 15.39, 78.23),
            station("Troll", 2.54, -72.01),
        ],
    }
}

#[test]
fn one_day() {
    let mut b = Bench::build(config()).unwrap();
    let mut eclipses = 0;
    let mut aos = std::collections::BTreeMap::<String, usize>::new();
    let (mut min_soc, mut max_store) = (1.0f64, 0.0f64);
    for i in 0..(24 * 60) {
        b.advance_native(60.0);
        let s = b.snapshot();
        min_soc = min_soc.min(s.soc);
        max_store = max_store.max(s.storage_gbit);
        for e in &s.events {
            if i < 120 || e.kind == "fault" { println!("{} {:>9} {:>8} {}", e.time, e.source, e.kind, e.message); }
            if e.kind == "eclipse" && e.message.contains("entry") { eclipses += 1; }
            if e.kind == "aos" { *aos.entry(e.source.clone()).or_default() += 1; }
        }
        if i == 30 { let sat = s.sat.as_ref().unwrap(); println!("t+30m utc={} tdb={} lat={:.2} lon={:.2} alt={:.1}km sunlit={}", s.utc, s.tdb, sat.lat, sat.lon, sat.alt/1e3, sat.sunlit); }
    }
    let s = b.snapshot();
    println!("end {} eclipses={eclipses} aos={aos:?} min_soc={min_soc:.2} soc={:.2} max_store={max_store:.1} store={:.1}", s.utc, s.soc, s.storage_gbit);
    for l in &s.links { println!("{:?}", l); }
    assert!((14..=16).contains(&eclipses));
    assert!(aos["Svalbard"] >= 10);
}
