# Structure debt

The 13 oversized files frozen in `structure-baseline.json` on 2026-11-14 all belonged to the WPF
tree and left with it on 2026-11-29 (ADR 0024). The baseline's `lines` section is empty.

Rust code has no debt rows. A new oversized Rust file is a structure-check failure, not a row here.
