// Row-count parity tests against psse-rs reference RPFs (requires local test data).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use raptrix_cim_arrow::{
    RPF_VERSION, TABLE_AREAS, TABLE_BRANCHES, TABLE_BUSES, TABLE_GENERATORS, TABLE_LOADS,
    TABLE_OWNERS, TABLE_SWITCHED_SHUNTS, TABLE_TRANSFORMERS_2W, TABLE_ZONES, rpf_file_metadata,
    summarize_rpf,
};
use raptrix_pslf_rs::{ExportOptions, write_pslf_to_rpf_with_options};
use tempfile::TempDir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn psse_reference_rpf(name: &str) -> PathBuf {
    let compare = repo_root()
        .join("tests/compare/psse")
        .join(format!("{name}.rpf"));
    if compare.exists() {
        return compare;
    }
    repo_root()
        .join("../raptrix-psse-rs/tests/data/external")
        .join(format!("{name}.rpf"))
}

fn first_local_pair() -> Option<(PathBuf, Option<PathBuf>, PathBuf)> {
    let networks = repo_root().join("tests/networks");
    let entries = fs::read_dir(&networks).ok()?;
    let mut epcs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("epc"))
        })
        .collect();
    epcs.sort();
    for epc in epcs {
        let stem = epc.file_stem()?.to_str()?;
        let rpf = psse_reference_rpf(stem);
        if !rpf.exists() {
            continue;
        }
        let version = rpf_file_metadata(&rpf)
            .ok()
            .and_then(|meta| meta.get("rpf_version").cloned())
            .unwrap_or_default();
        if version != RPF_VERSION {
            continue;
        }
        let dyd = companion(&networks, stem, &["dyd"]);
        return Some((epc, dyd, rpf));
    }
    None
}

fn companion(dir: &Path, stem: &str, exts: &[&str]) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut matches: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let ext_ok = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| exts.iter().any(|want| ext.eq_ignore_ascii_case(want)));
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            ext_ok
                && (name.eq_ignore_ascii_case(stem)
                    || name
                        .to_ascii_lowercase()
                        .starts_with(&format!("{}_", stem.to_ascii_lowercase())))
        })
        .collect();
    matches.sort_by_key(|path| path.file_name().map(|n| n.len()).unwrap_or(usize::MAX));
    matches.into_iter().next()
}

fn compare_table_rows(pslf: &Path, psse: &Path, table: &str) -> Result<(usize, usize)> {
    let left = summarize_rpf(pslf)?;
    let right = summarize_rpf(psse)?;
    let l = left
        .tables
        .iter()
        .find(|t| t.table_name == table)
        .map(|t| t.rows)
        .unwrap_or(0);
    let r = right
        .tables
        .iter()
        .find(|t| t.table_name == table)
        .map(|t| t.rows)
        .unwrap_or(0);
    Ok((l, r))
}

#[test]
fn local_core_table_parity_when_reference_exists() -> Result<()> {
    let Some((epc, dyd, psse_rpf)) = first_local_pair() else {
        eprintln!("[skip] no local EPC with a same-version reference RPF");
        return Ok(());
    };

    let tmp = TempDir::new()?;
    let out = tmp.path().join("converted.rpf");
    write_pslf_to_rpf_with_options(
        epc.to_str().unwrap(),
        dyd.as_ref().and_then(|path| path.to_str()),
        out.to_str().unwrap(),
        &ExportOptions::default(),
    )?;

    for table in [
        TABLE_BUSES,
        TABLE_BRANCHES,
        TABLE_GENERATORS,
        TABLE_LOADS,
        TABLE_TRANSFORMERS_2W,
        TABLE_AREAS,
        TABLE_ZONES,
        TABLE_OWNERS,
    ] {
        let (l, r) = compare_table_rows(&out, &psse_rpf, table)?;
        assert_eq!(l, r, "table {table}: PSLF={l} PSSE={r}");
    }

    let (svd_l, svd_r) = compare_table_rows(&out, &psse_rpf, TABLE_SWITCHED_SHUNTS)?;
    assert!(
        svd_l > 0,
        "PSLF should have switched_shunts rows (got {svd_l})"
    );
    assert!(
        svd_r > 0,
        "PSSE should have switched_shunts rows (got {svd_r})"
    );

    Ok(())
}

#[test]
fn synthetic_epc_branch_orientation_bus_aggregates_and_shunt_fk_parity() -> Result<()> {
    use arrow::array::{Array, DictionaryArray, Float64Array, Int32Array, StringArray};
    use arrow::datatypes::Int32Type;
    use raptrix_cim_arrow::{TABLE_SWITCHED_SHUNT_BANKS, read_rpf_tables};
    use std::collections::HashMap;
    use std::io::Write;

    let epc = "\
title
parity_fixture
solution parameters
sbase 100
bus data
1 SLACK 230 0 0 0 : 0 1.02 1.02 0 1 1
2 LOAD  230 0 0 0 : 1 1.00 1.00 0 1 1
load data
2 LOAD 230 1 : 1 40 15
generator data
1 SLACK 230 1 : 1 0 0 0 0 0 0 0 40 100 15 0 80 -40 100
branch data
1 SLACK 230 2 LOAD 230 1 : 1 0.02 0.12 0.04 150 160 170
svd data
2 LOAD 230 0 0 1 : 1 1 0 0 0 0 0 0 0.25 0 0 0.02 /
2 0.25 0 0
2 LOAD 230 0 0 2 : 1 1 0 0 0 0 0 0 0.10 0 0 0.02 /
1 0.10 0 0
end
";
    let tmp = TempDir::new()?;
    let epc_path = tmp.path().join("parity.epc");
    let mut f = fs::File::create(&epc_path)?;
    f.write_all(epc.as_bytes())?;
    let out = tmp.path().join("parity.rpf");

    write_pslf_to_rpf_with_options(
        epc_path.to_str().unwrap(),
        None,
        out.to_str().unwrap(),
        &ExportOptions::default(),
    )?;

    let tables: HashMap<_, _> = read_rpf_tables(&out)?.into_iter().collect();
    let branches = &tables[TABLE_BRANCHES];
    assert_eq!(branches.num_rows(), 1);
    let from = branches
        .column_by_name("from_bus_id")
        .unwrap()
        .as_any()
        .downcast_ref::<Int32Array>()
        .unwrap();
    let to = branches
        .column_by_name("to_bus_id")
        .unwrap()
        .as_any()
        .downcast_ref::<Int32Array>()
        .unwrap();
    let r = branches
        .column_by_name("r")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    let x = branches
        .column_by_name("x")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    let b = branches
        .column_by_name("b_shunt")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    assert_eq!((from.value(0), to.value(0)), (1, 2));
    assert!((r.value(0) - 0.02).abs() < 1e-12);
    assert!((x.value(0) - 0.12).abs() < 1e-12);
    assert!((b.value(0) - 0.04).abs() < 1e-12);
    for col_name in ["g_from", "b_from", "g_to", "b_to"] {
        let c = branches.column_by_name(col_name).unwrap();
        assert_eq!(c.null_count(), 1, "EPC branch {col_name} must remain null");
    }

    // Bus aggregates: bus 2 p_sched = -0.40 pu, q_sched = -0.15 pu, g/b_shunt = 0.0 (no branch folding)
    let buses = &tables[TABLE_BUSES];
    let bus_ids = buses
        .column_by_name("bus_id")
        .unwrap()
        .as_any()
        .downcast_ref::<Int32Array>()
        .unwrap();
    let p_sched = buses
        .column_by_name("p_sched")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    let q_sched = buses
        .column_by_name("q_sched")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    let g_shunt = buses
        .column_by_name("g_shunt")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    let b_shunt = buses
        .column_by_name("b_shunt")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap();
    for i in 0..bus_ids.len() {
        assert!(g_shunt.value(i).abs() < 1e-12);
        assert!(b_shunt.value(i).abs() < 1e-12);
        if bus_ids.value(i) == 2 {
            assert!((p_sched.value(i) - -0.40).abs() < 1e-12);
            assert!((q_sched.value(i) - -0.15).abs() < 1e-12);
        }
    }

    // Non-null Dict(Int32, Utf8) shunt_id FK join across multiple shunts at the same bus
    let shunts = &tables[TABLE_SWITCHED_SHUNTS];
    let banks = &tables[TABLE_SWITCHED_SHUNT_BANKS];
    assert_eq!(shunts.num_rows(), 2);
    assert_eq!(banks.num_rows(), 3);
    let decode = |arr: &dyn Array| -> Vec<String> {
        let dict = arr
            .as_any()
            .downcast_ref::<DictionaryArray<Int32Type>>()
            .unwrap();
        let vals = dict
            .values()
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap();
        (0..dict.len())
            .map(|i| vals.value(dict.key(i).unwrap()).to_string())
            .collect()
    };
    assert_eq!(
        decode(shunts.column_by_name("shunt_id").unwrap().as_ref()),
        vec!["2_shunt_1", "2_shunt_2"]
    );
    assert_eq!(
        decode(banks.column_by_name("shunt_id").unwrap().as_ref()),
        vec!["2_shunt_1", "2_shunt_1", "2_shunt_2"]
    );

    Ok(())
}
