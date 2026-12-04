//! Lecture de l'EDID d'un écran (nom, fabricant, n° de série, date, taille) et des chemins d'écran Windows.

/// « \\?\DISPLAY#DELA1B2#5&2d2e&0&UID4352#{e6f07b5f-…} » → « DISPLAY\DELA1B2\5&2d2e&0&UID4352 »
pub fn instance_from_path(path: &str) -> Option<String> {
    let p = path.strip_prefix(r"\\?\").unwrap_or(path);
    let parts: Vec<&str> = p.split('#').collect();
    (parts.len() >= 3).then(|| parts[..3].join("\\"))
}

/// Détails lus dans l'EDID de l'écran (enregistré par Windows)
#[derive(Clone, Debug, Default)]
pub struct Edid {
    pub vendor: String,
    pub name: String,
    pub serial: String,
    pub year: i64,
    pub week: i64,
    pub diagonal: Option<f64>,
}

pub fn parse_edid(e: &[u8]) -> Option<Edid> {
    if e.len() < 128 || e[..8] != [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0] {
        return None;
    }
    let m = u16::from_be_bytes([e[8], e[9]]);
    let letter = |v: u16| (((v & 0x1F) as u8) + b'A' - 1) as char;
    let vendor: String = [letter(m >> 10), letter(m >> 5), letter(m)]
        .iter()
        .collect();
    let mut name = String::new();
    let mut serial = String::new();
    for off in [54usize, 72, 90, 108] {
        let d = &e[off..off + 18];
        if d[0] == 0 && d[1] == 0 && d[2] == 0 {
            let text: String = d[5..18]
                .iter()
                .take_while(|&&c| c != 0x0A && c != 0)
                .map(|&c| c as char)
                .collect::<String>()
                .trim()
                .to_string();
            match d[3] {
                0xFC => name = text,
                0xFF => serial = text,
                _ => {}
            }
        }
    }
    let (h, v) = (e[21] as f64, e[22] as f64);
    let diagonal = (h > 0.0).then(|| ((h * h + v * v).sqrt() / 2.54 * 10.0).round() / 10.0);
    Some(Edid {
        vendor,
        name,
        serial: if serial == "0" { String::new() } else { serial },
        year: e[17] as i64 + 1990,
        week: e[16] as i64,
        diagonal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edid_et_chemins() {
        let mut e = vec![0u8; 128];
        e[..8].copy_from_slice(&[0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0]);
        e[8] = 0x10; // « DEL »
        e[9] = 0xAC;
        e[16] = 12;
        e[17] = 32;
        e[21] = 60;
        e[22] = 34;
        e[72..77].copy_from_slice(&[0, 0, 0, 0xFC, 0]);
        e[77..90].copy_from_slice(b"DELL U2723QE\n");
        let d = parse_edid(&e).unwrap();
        assert_eq!(
            (
                d.vendor.as_str(),
                d.name.as_str(),
                d.year,
                d.week,
                d.diagonal
            ),
            ("DEL", "DELL U2723QE", 2022, 12, Some(27.2))
        );
        assert_eq!(
            instance_from_path(
                r"\\?\DISPLAY#DELA1B2#5&2d2e&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}"
            )
            .as_deref(),
            Some(r"DISPLAY\DELA1B2\5&2d2e&0&UID4352")
        );
    }
}
