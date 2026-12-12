//! VS Code kengaytmasidagi lugat.json src/lugat.rs bilan bir xil ekanini tekshiradi.
//! Agar bu test yiqilsa: `cd vscode && npm run lugat`.

/// src/lugat.rs dagi `("uz", "rust")` juftlarini o'qiydi.
fn lugat() -> Vec<(String, String)> {
    let manba = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lugat.rs")).unwrap();
    manba
        .lines()
        .filter_map(|q| {
            let q = q.trim().strip_prefix("(\"")?;
            let (k, qolgan) = q.split_once("\", \"")?;
            let v = qolgan.split_once('"')?.0;
            Some((k.to_string(), v.to_string()))
        })
        .collect()
}

#[test]
fn lugat_json_mos() {
    let json = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/vscode/lugat.json")).unwrap();
    let lugat = lugat();
    let mut soni = 0;
    for qator in json.lines() {
        let q = qator.trim().trim_end_matches(',');
        if let Some((k, v)) = q.split_once("\": \"") {
            soni += 1;
            let (k, v) = (k.trim_start_matches('"'), v.trim_end_matches('"'));
            assert!(
                lugat.contains(&(k.to_string(), v.to_string())),
                "lugat.json da ortiqcha: {k} → {v}"
            );
        }
    }
    assert_eq!(soni, lugat.len(), "lugat.json eskirgan — `cd vscode && npm run lugat`");
}
