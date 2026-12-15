# Changelog — raptrix-pslf-rs

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.8.0] - 2026-12-14

### RPF v0.14.7 (raptrix-cim-arrow 0.8.0)

- Clean-cut upgrade to RPF `v0.14.7` via `raptrix-cim-arrow` 0.8.0; writers emit `v0.14.7` and readers accept `v0.14.7` / `0.14.7` only.
- Unified `Int32` dictionary indices, non-null deterministic `shunt_id` foreign keys on `switched_shunt_banks`, required `dc_converters` (#19), and canonical `Timestamp(Microsecond, UTC)` timestamps.

## [0.7.6] - 2026-11-11

### RPF v0.14.6 (raptrix-cim-arrow 0.7.7)

- Writers stamp `v0.14.6`. Readers still accept `v0.14.5`. `metadata.raptrix_version` is the schema stamp, matching the file header.
- EPC/DYD still omits `computational_load_profiles`. `ExportOptions.computational_load_profiles` emits supplied rows and leaves unset v0.14.6 fields null.

## [0.7.5] - 2026-10-16

### RPF v0.14.5 (raptrix-cim-arrow 0.7.6) — dynamics vocabulary

- Pin `raptrix-cim-arrow` to git tag `v0.7.6`. Writers stamp `v0.14.5`. Readers accept `v0.14.5` and `0.14.5` only. Re-export every cached `.rpf`.
- DYD numeric tails are `p1`..`pN`. `p0` is not written. A model whose token count matches the shared dictionary also stores those names, `params_named`, and `dict_code`. A different length stays positional and sets `token_count_mismatch`.
- `GENROU`, `GENROE`, `GENSAL`, `GENSAE`, and `GENCLS` fill `classical_params` from dictionary `H`, `D`, and `xd_prime` only when the length matches. `GENCLS` has no `xd_prime`.

## [0.7.4] - 2026-09-22

### RPF v0.14.4 (raptrix-cim-arrow 0.7.4) — converter table and branch-end shunts

- Pin `raptrix-cim-arrow` to git tag `v0.7.4` and `arrow` **59.3**.
- Writer stamps `v0.14.4`. The linked reader accepts only `v0.14.4` and `0.14.4`.
  v0.14.3 and every older stamp are rejected. Re-export cached `.rpf` files.
  `v0.15.0` is reserved and is not used.
- `dc_lines_2w` stays 15 columns and stays the empty table this exporter writes.
  `p_setpoint_mw` is rectifier DC power.
- Always emit `dc_converters`, including zero rows. It is not one of the 18
  canonical tables. Stamp `raptrix.features.dc_converters=true`.
  `RootWriteOptions.include_dc_converters` stays at its default `true`.
  The internal multi-terminal stub is not written as rows. Two-terminal DC
  sections are not ingested.
- `branches` is 36 columns. Trailing `g_from`, `b_from`, `g_to`, and `b_to`
  are null. `b_shunt` stays total line charging. Bus shunt aggregation is unchanged.
- `computational_load_profiles` stays omitted. `computational_load_mode` stays null.
  `perc1_params` is unchanged.
- Switched-shunt control columns stay null. Facility-membership flags stay null.

## [0.7.3] - 2026-09-09

### RPF v0.14.3 (raptrix-cim-arrow 0.7.3) — switched-shunt control pad

- Pin `raptrix-cim-arrow` to git tag `v0.7.3` and `arrow` **59.3**.
- Writer stamps `v0.14.3`. Pad `switched_shunts.shunt_control_mode` and
  `regulated_bus_id` as **null**. Do not invent PSS/E MODSW from EPC SVD.
- Dual-read v0.14.2 / v0.14.1 / v0.14.0 / v0.13.x.
- Toolchain **1.97.1**.

### Golden corpus

- Local licensed decks under `tests/networks/` participate in the golden sweep
  when present. Canonical `tests/golden/` output is dynamic when a DYD companion
  is present.

### Fixed

- **Windows-1252 EPC/DYD titles**: bytes `0x93` / `0x94` in title lines are
  decoded instead of dropping the line.
- Trailing nullable transformer columns added by later RPF minors (tap
  control on v0.14.2) are padded null so local sibling `raptrix-cim-arrow`
  patches still export.

---

## [0.7.1] - 2026-08-19

### RPF v0.14.1 (raptrix-cim-arrow 0.7.1) — additive membership flags

- Emit trailing nullable `is_secured` / `is_bes` / `is_bps` / `is_bptf` as **null**
  on `branches`, `transformers_2w`, `transformers_3w`, and `multi_section_lines`.
  Do not invent BES from kV.
- Writer stamps `v0.14.1`. Readers still accept v0.14.1 / v0.14.0 / v0.13.x.
- Pin `raptrix-cim-arrow` to published git tag `v0.7.1`.

---

## [0.7.0] - 2026-08-16

### RPF v0.14.0 (raptrix-cim-arrow 0.7.0) — additive MINOR

- Bump to `raptrix-cim-arrow` **0.7.0** / RPF **v0.14.0**. No RAW/EPC semantic change.
- `contingencies` uses the shared 10-column schema; `tpl_category` and `reserved` stay null (zero-row stub).
- `contingency_sequences` is omitted (`include_contingency_sequences = false`).
- Readers accept v0.14.0, v0.13.1, and v0.13.0. Pre-0.13 still requires re-export.
- Dependency: git tag `v0.7.0`.

### Bus type fidelity

- Map PSLF `ty=0` to explicit `Slack`. Do not leave a case with zero slack buses for a downstream auto-pick.
- Demote offline plant buses (`ty=2` without an in-service machine) to `PQ`.
- Keep out-of-service branch rows (`status=false`).
- Canonical local corpus remains `tests/golden/` (not stale `tests/compare/`).

### Branch / transformer impedance (system pu)

- Stop writing branch/transformer `r`/`x`/`b` as physical ohms via \(Z_\mathrm{base}\). Emit **system-base pu**.
- `transformers_2w.phase_shift` exported in **degrees** per the RPF field guide (was incorrectly converted to radians).

### Operating-state replay

- Export `buses.v_mag_set` from EPC `bus.volt` (operating-point seed), not `bus.vsched`.
- Preserve `bus.vsched` as the AVR target in `generators.params["vs"]`, replacing the commonly placeholder machine `vs`.
- Keep inactive switched-shunt rows and step capability, but force `current_step=0` and `b_init_pu=0` so offline SVD devices do not inject reactive power.

---

## [0.6.0] - 2026-07-30

### RPF **v0.13.0** (`raptrix-cim-arrow` **0.6.0**)

- **Emit RPF v0.13.0 only** (clean cut; re-export required for all pre-0.13 `.rpf` files).
- Provenance: `source_format=pslf_epc`, `source_format_version` null (no EPC rev stamp), `source_identity_scheme=dense_bus_id`.
- Bus types as dictionary tokens `PQ`/`PV`/`Slack`; `controlled_bus_id` null for local IREG; native UTC timestamps.
- Optional `mrid` on loads/shunts (null from PSLF); `classical_params` column on dynamics (null — DYD params are positional).
- Root metadata stamps `rpf.identity.model=hybrid_solver_flat_v1`.
- **`baseline_source_case_id`** replaces any prior `original_sentinel_case_id` wire name (null on standard PSLF planning exports).
- **Dependency**: `raptrix-cim-arrow` **0.6.0** / git tag **`v0.6.0`**.

---

## [0.5.7] - 2026-07-16

### RPF **v0.12.5** (`raptrix-cim-arrow` **0.5.7**)

- **Emit RPF v0.12.5**: every `.rpf` carries `raptrix.version` / contract **v0.12.5**.
- **Nullable trailing `buses.latitude` / `buses.longitude`**: emitted as null (PSLF EPC has no standard WGS84 bus coordinates). Electrical planning payload unchanged from 0.5.6 aside from the contract stamp.
- **No re-export required** for existing **v0.12.1+** `.rpf` files.
- **Dependency**: `raptrix-cim-arrow` **0.5.7** / git tag **`v0.5.7`**.

---

## [0.5.6] - 2026-07-02

### RPF **v0.12.4** (`raptrix-cim-arrow` **0.5.6**)

- **Emit RPF v0.12.4**: version stamp and reader pin only on the planning export path; nullable v0.12.3/v0.12.4 metadata columns remain null and optional solved-state tables zero-row.
- **No re-export required** for existing **v0.12.1+** `.rpf` files.
- **Dependency**: `raptrix-cim-arrow` **0.5.6** / git tag **`v0.5.6`**.

---

## [0.5.4] - 2026-06-15

### RPF **v0.12.2** (`raptrix-cim-arrow` **0.5.4**)

- **Emit v0.12.2**: every `.rpf` from this crate carries `raptrix.version` / contract **v0.12.2** (via `raptrix-cim-arrow::SCHEMA_VERSION`) and file metadata **`rpf.mrid_support = v1`**.
- **Additive nullable `mrid` column** on `branches`, `generators`, `transformers_2w`, and `transformers_3w`. PSLF exports populate deterministic vendor-path identifiers (`BR_`, `GEN_`, `XF2_`, `XF3_`, star-leg `{parent}_H/_M/_L` suffixes) on all new writes.
- **No re-export required** for existing v0.12.1 files — readers pad missing trailing columns as null. Downstream tools should prefer `mrid` for equipment_id mapping.
- **Dependency**: `raptrix-cim-arrow` **0.5.4** / git **`c45256e`**.

---

## [0.5.3] - 2026-06-10

### RPF **v0.12.1** (`raptrix-cim-arrow` **0.5.3**)

- **Emit-only v0.12.1**: every `.rpf` from this crate carries `raptrix.version` / contract **v0.12.1** (via `raptrix-cim-arrow::SCHEMA_VERSION`). Optional `remedial_action_schemes` / `contingency_island_analysis` root tables are not emitted on the standard PSLF path.
- **Export parity** with `raptrix-psse-rs` v0.12.1: metadata modern-grid flags, generator `params` maps, branch/transformer nominal kV resolution (opposite-bus fallback), `generators.controlled_bus_id` IREG semantics, full `transformers_3w` schema columns, root metadata keys (`rpf.case_mode`, `rpf.default_shunt_control_mode`, `rpf.loads.zip_fidelity_presence`, etc.), and pre-write export invariant checks.
- **`SUPPORTED_RPF_VERSIONS`** in the linked crate accepts **only** **v0.12.1** / **0.12.1** — re-export all cached `.rpf` files.
- **Dependency**: `raptrix-cim-arrow` **0.5.3** / git **`298f9958cb9a551e273257f045bcadc1c72cf7bb`**.
- **CI**: GitHub workflows for fmt/clippy/test, version consistency, and public-safety hygiene (mirrors `raptrix-psse-rs`).
- **Release**: GitHub Release workflow builds Windows, Linux, and macOS (Apple Silicon) binaries when version tag `v0.5.3` is pushed.

---

## [0.1.0] — Initial scaffold

- Project scaffold mirroring `raptrix-psse-rs` architecture.
- EPC + DYD parser and canonical RPF export.
- Cross-tool row-count parity tests with `raptrix-psse-rs` where cases overlap.
