// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-kernel-suse — SUSE/openSUSE kernel meta-component CLI.
//!
//! Commands:
//!   params <root> [--rw] [--extra K=V]... print kernel cmdline (ro default)
//!   plan <root> [--rw] [--extra K=V]...   print ordered install plan
//!   modules | conf | packages | flavors | demo

use sigmaos_kernel_suse_lib::profile::{self, InstallStep, KernelParams, DEFAULT_EXTRA};
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-kernel-suse params|plan <root> [--rw] [--extra K=V]... | modules|conf|packages|flavors|demo";

fn parse_args(args: &[String]) -> Result<(String, bool, Vec<String>), String> {
    let root = args.first().ok_or("missing root device spec")?.clone();
    let mut rw = false; // SUSE defaults to ro
    let mut extra: Vec<String> = DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--rw" => rw = true,
            "--ro" => rw = false,
            "--no-defaults" => extra.clear(),
            "--extra" => {
                let v = args.get(i + 1).ok_or("--extra needs K=V")?;
                extra.push(v.clone());
                i += 1;
            }
            other => return Err(format!("unknown arg: {other}")),
        }
        i += 1;
    }
    Ok((root, rw, extra))
}

fn params_from(args: &[String]) -> Result<KernelParams, String> {
    let (root, rw, extra) = parse_args(args)?;
    profile::kernel_params(&root, rw, extra).map_err(|e| e.to_string())
}

fn modules_vec() -> Vec<String> {
    profile::DRACUT_MODULES
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn print_plan(p: &KernelParams) {
    for step in profile::install_plan(p, &modules_vec()) {
        match step {
            InstallStep::ZypperInstall { packages } => {
                println!("{}", profile::render_zypper_step(&packages));
            }
            InstallStep::WriteDracutConf { .. } => {
                println!("# write /etc/dracut.conf.d/sigmaos.conf:");
                print!("{}", profile::render_dracut_conf(&modules_vec()));
            }
            InstallStep::DracutRebuild => println!("dracut --regenerate-all --force"),
            InstallStep::BootloaderUpdate => {
                println!("grub2-mkconfig -o /boot/grub2/grub.cfg   # or kernel-install/ukify UKI")
            }
            InstallStep::BootloaderEntry { cmdline } => {
                println!("# bootloader entry cmdline: {cmdline}");
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "params" => match params_from(&args[1..]) {
            Ok(p) => {
                println!("{}", p.cmdline());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sigmaos-kernel-suse: {e}");
                ExitCode::FAILURE
            }
        },
        "plan" => match params_from(&args[1..]) {
            Ok(p) => {
                print_plan(&p);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sigmaos-kernel-suse: {e}");
                ExitCode::FAILURE
            }
        },
        "modules" => {
            println!("{}", profile::DRACUT_MODULES.join(" "));
            ExitCode::SUCCESS
        }
        "conf" => {
            print!("{}", profile::render_dracut_conf(&modules_vec()));
            ExitCode::SUCCESS
        }
        "packages" => {
            println!("{}", profile::SUSE_KERNEL_PACKAGES.join(" "));
            ExitCode::SUCCESS
        }
        "flavors" => {
            println!("{}", profile::KERNEL_FLAVORS.join(" "));
            ExitCode::SUCCESS
        }
        "demo" => {
            let p = profile::kernel_params(
                "UUID=1234-ABCD",
                false,
                DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
            )
            .expect("valid demo params");
            println!("cmdline: {}", p.cmdline());
            print_plan(&p);
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-kernel-suse: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
