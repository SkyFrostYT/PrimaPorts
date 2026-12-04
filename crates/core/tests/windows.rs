//! Tests réels sous Windows (intégration continue) : le vrai collecteur sur la vraie machine.
#![cfg(windows)]
use primaports_core::{collect::Collector, engine::Engine, win};

#[test]
fn collecte_reelle_rapide_et_coherente() {
    let mut c = Collector::new();
    let t = std::time::Instant::now();
    let s = c.collect();
    let first = t.elapsed();
    assert!(!s.computer.name.is_empty(), "nom du PC");
    assert!(s.generated_at.ends_with('Z'));
    // Toute prise citée par un appareil existe
    for d in &s.devices {
        if let Some(p) = &d.port_ref {
            assert!(s.port(p).is_some(), "prise inconnue {p} pour {}", d.id);
        }
    }
    let t = std::time::Instant::now();
    let s2 = c.collect();
    eprintln!(
        "collecte : {:?} (première), {:?} (suivante), {} appareils, {} prises",
        first,
        t.elapsed(),
        s2.devices.len(),
        s2.ports.len()
    );
    // Le moteur l'accepte et calcule prises et conseils
    let dir = std::env::temp_dir().join(format!("primaports-win-{}", std::process::id()));
    let mut e = Engine::open(&dir);
    e.apply(s);
    e.apply(s2);
    let json = serde_json::to_value(e.snapshot.as_ref().unwrap()).unwrap();
    assert!(json["power"]["onAC"].is_boolean());
    assert!(json["diagnostic"]["lanes"].is_array());
}

#[test]
fn ejection_d_un_appareil_inexistant_refusee_proprement() {
    let r = win::eject(r"USB\VID_0000&PID_0000\PRIMAPORTS-TEST");
    assert!(!r.ok);
    assert_eq!(r.code, 13, "CR_NO_SUCH_DEVNODE");
}

#[test]
fn surveillance_branchee_sans_erreur() {
    primaports_core::watch::start(|_| {});
}
