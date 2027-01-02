# SigmaOS-kernel-suse

SUSE/openSUSE kernel meta-component: zypper package plan, dracut modules, kernel cmdline

**Status:** Beta · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `kernel`, `suse-kernel-profile`, `dracut-plan`, `kernel-cmdline`
- **Depends on:** none declared
- **Test evidence:** `7 tests green; CLI e2e verified (demo/params/plan/modules/conf/packages/flavors)`
- **Next milestone:** kernel flavor install plans (azure/rt/vanilla), UKI/ukify path, kGraft livepatch

## Modules

- `profile`

## Overview

SUSE/openSUSE kernel meta-component — zypper package plan, dracut
modules, kernel command line. SUSE member of the
`SigmaOS-kernel-<distro>` variant family.

- **Category:** Boot / Kernel
- **Language:** Rust
- **Provides:** kernel, suse-kernel-profile, dracut-plan, kernel-cmdline

## What it does

- **`SUSE_KERNEL_PACKAGES`** — ordered zypper set: `kernel-default
  kernel-default-devel kernel-headers kernel-firmware dracut grub2
  shim mokutil kernel-ucode-intel kernel-ucode-amd`.
- **`KERNEL_FLAVORS`** — `kernel-default`, `kernel-azure`,
  `kernel-rt`, `kernel-vanilla`.
- **`DRACUT_MODULES`** — `add_dracutmodules` entries for
  `/etc/dracut.conf.d/sigmaos.conf` (storage/fs/network).
- **`KernelParams`** — root spec + **`ro` default** +
  `DEFAULT_EXTRA` (`quiet splash`); `--no-defaults`/`--extra`
  overrides; whitespace rejected.
- **`install_plan`** — ordered `InstallStep`s: zypper →
  dracut.conf.d → `dracut --regenerate-all --force` →
  grub2-mkconfig / kernel-install / ukify UKI → bootloader cmdline.
- **`render_dracut_conf`/`render_zypper_step`** — config/command
  text.

## CLI

```sh
sigmaos-kernel-suse params 'UUID=1234-ABCD' --extra foo=bar
sigmaos-kernel-suse plan 'UUID=x' --rw
sigmaos-kernel-suse modules|conf|packages|flavors|demo
```

## Honest limits

Plan/config *generation* only — does not run zypper, dracut, or
bootloaders. Replaces the docs-only scaffold with a real tested
implementation (siblings: `SigmaOS-kernel-ubuntu`,
`SigmaOS-kernel-debian`, `SigmaOS-kernel-mint`,
`SigmaOS-kernel-fedora`, `SigmaOS-kernel-arch`,
`SigmaOS-kernel-gentoo`, `SigmaOS-kernel-zorin`,
`SigmaOS-kernel-rhel`, `SigmaOS-kernel-rocky`,
`SigmaOS-kernel-vanilla`).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Build & Test

```shn```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-suse)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
