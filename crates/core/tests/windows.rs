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
    eprintln!("collecte : {:?} (première), {:?} (suivante), {} appareils, {} prises", first, t.elapsed(), s2.devices.len(), s2.ports.len());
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

#[test]
fn debit_en_direct_releve_rapide() {
    use primaports_core::collect::system::net_samples;
    let a = net_samples();
    let t = std::time::Instant::now();
    let b = net_samples();
    eprintln!("relevé réseau : {:?}, {} connexions", t.elapsed(), b.len());
    for x in &b {
        assert!(x.id.starts_with("NET:{"), "{}", x.id);
        if let Some(y) = a.iter().find(|y| y.id == x.id) {
            assert!(x.rx >= y.rx && x.tx >= y.tx, "compteurs croissants");
        }
    }
    // Chaque connexion relevée est aussi un appareil de la collecte (mêmes identifiants)
    let s = Collector::new().collect();
    for x in &b {
        assert!(s.devices.iter().any(|d| d.id == x.id), "connexion {} absente des appareils", x.id);
    }
}

#[test]
fn alimentation_instantanee_et_sorties_video() {
    use primaports_core::collect::system::{display_targets, power_now};
    let p = power_now();
    eprintln!("alimentation : secteur {}, batterie {}, {:?} W", p.on_ac, p.has_battery, p.draw_w);
    assert!(p.draw_w.is_none() || (!p.on_ac && p.has_battery));
    // Sortie vidéo : empreinte de 12 caractères hexadécimaux, stable d'une lecture à l'autre
    let a = display_targets();
    let b = display_targets();
    for t in &a {
        assert!(t.output.is_empty() || (t.output.len() == 12 && t.output.chars().all(|c| c.is_ascii_hexdigit())), "{}", t.output);
        assert_eq!(b.iter().find(|x| x.instance == t.instance).map(|x| &x.output), Some(&t.output));
    }
}
