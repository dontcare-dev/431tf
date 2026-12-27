use rand::{rngs::OsRng, RngCore};
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=VERCEL_GIT_COMMIT_SHA");
    let mut secret = [0u8; 32];
    OsRng.fill_bytes(&mut secret);
    let encoded = secret.iter().map(|byte| format!("{:02x}", byte)).collect::<String>();
    let output = format!("pub const WAF_SECRET: &str = \"{}\";\n", encoded);
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set")).join("waf_secret.rs");
    fs::write(path, output).expect("write generated WAF secret");
}
