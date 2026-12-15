// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
fn main() {
    println!("cargo:rerun-if-changed=src/malloc.c");

    cc::Build::new().file("src/malloc.c").compile("malloc");
}
