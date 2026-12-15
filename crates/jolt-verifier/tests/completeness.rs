#![expect(
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
    dead_code,
    reason = "the shared support module is compiled into every integration-test target but only partially used per feature configuration."
)]

#[path = "completeness/mod.rs"]
mod completeness;
mod support;
