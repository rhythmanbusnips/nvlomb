// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use jolt_cuda_build::Build;
use std::io::Result;

fn main() -> Result<()> {
    Build::new("jolt-kernels-cuda")
        .enabled(cfg!(feature = "cuda"))
        .compile()
}
