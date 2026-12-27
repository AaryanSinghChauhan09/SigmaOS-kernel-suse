//! SUSE/openSUSE kernel meta-component profile.
//!
//! Models the SUSE-side kernel bring-up: zypper package selection
//! (`kernel-default`, `kernel-headers`, `dracut`, `grub2`,
//! `shim`/`mokutil`, firmware), the dracut configuration
//! drop-in, kernel command-line construction (`ro` default +
//! `quiet splash`), and an ordered install plan. Mechanism layer
//! only — emits plans/commands, does not run zypper or dracut.

use serde::{Deserialize, Serialize};

/// Packages the SUSE kernel profile installs (ordered).
/// `kernel-default` is the generic flavor; `kernel-azure`/
/// `kernel-rt` are flavor alternatives.
pub const SUSE_KERNEL_PACKAGES: &[&str] = &[
    "kernel-default",
    "kernel-default-devel",
    "kernel-headers",
    "kernel-firmware",
    "dracut",
    "grub2",
    "shim",
    "mokutil",
    "kernel-ucode-intel",
    "kernel-ucode-amd",
];

/// Alternative kernel flavors (zypper pattern swap).
pub const KERNEL_FLAVORS: &[&str] = &[
    "kernel-default",
    "kernel-azure",
    "kernel-rt",
    "kernel-vanilla",
];

/// Dracut modules force-included via
/// `/etc/dracut.conf.d/sigmaos.conf` `add_dracutmodules`.
pub const DRACUT_MODULES: &[&str] = &[
    "kernel-network-modules",
    "kernel-modules",
    "sd-modules",
    "storage",
    "filesystems",
    "btrfs",
    "xfs",
    "ext4",
    "dm",
    "lvm",
    "crypt",
    "nfs",
    "cifs",
    "iscsi",
    "nbd",
    "resume",
    "usrmount",
    "busybox",
];

/// Default SUSE kernel cmdline extras.
pub const DEFAULT_EXTRA: &[&str] = &["quiet", "splash"];

/// Kernel command-line parameters for a SUSE install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelParams {
    /// Root device spec (`UUID=...`, `/dev/sda2`, `PARTUUID=...`).
    pub root: String,
    /// Read-only root (`rw` is the exception).
    pub rw: bool,
    /// Extra parameters appended verbatim.
    pub extra: Vec<String>,
}

impl KernelParams {
    /// Build the cmdline string.
    pub fn cmdline(&self) -> String {
        let mut parts = vec![format!("root={}", self.root)];
        parts.push(if self.rw {
            "rw".to_string()
        } else {
            "ro".to_string()
        });
        parts.extend(self.extra.iter().cloned());
        parts.join(" ")
    }
}

/// Ordered install-plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum InstallStep {
    /// `zypper --non-interactive install <pkgs...>`
    ZypperInstall {
        /// Packages to install.
        packages: Vec<String>,
    },
    /// Write `/etc/dracut.conf.d/sigmaos.conf`.
    WriteDracutConf {
        /// Dracut modules to force-include.
        modules: Vec<String>,
    },
    /// `dracut --regenerate-all --force`.
    DracutRebuild,
    /// `grub2-mkconfig` / `kernel-install` / `ukify` UKI.
    BootloaderUpdate,
    /// Bootloader entry cmdline hint.
    BootloaderEntry {
        /// Kernel command line for the boot entry.
        cmdline: String,
    },
}

/// Errors from profile validation.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    /// Root spec is empty.
    #[error("root device spec is empty")]
    EmptyRoot,
    /// Root spec contains whitespace.
    #[error("root device spec contains whitespace: {0}")]
    BadRoot(String),
    /// An extra cmdline param contains whitespace.
    #[error("extra param contains whitespace: {0}")]
    BadExtra(String),
}

/// Validate and build kernel params. Defaults to `ro`.
pub fn kernel_params(
    root: &str,
    rw: bool,
    extra: Vec<String>,
) -> Result<KernelParams, ProfileError> {
    if root.trim().is_empty() {
        return Err(ProfileError::EmptyRoot);
    }
    if root.chars().any(char::is_whitespace) {
        return Err(ProfileError::BadRoot(root.to_string()));
    }
    for e in &extra {
        if e.chars().any(char::is_whitespace) {
            return Err(ProfileError::BadExtra(e.clone()));
        }
    }
    Ok(KernelParams {
        root: root.to_string(),
        rw,
        extra,
    })
}

/// Build the ordered install plan.
pub fn install_plan(params: &KernelParams, modules: &[String]) -> Vec<InstallStep> {
    vec![
        InstallStep::ZypperInstall {
            packages: SUSE_KERNEL_PACKAGES.iter().map(|s| s.to_string()).collect(),
        },
        InstallStep::WriteDracutConf {
            modules: modules.to_vec(),
        },
        InstallStep::DracutRebuild,
        InstallStep::BootloaderUpdate,
        InstallStep::BootloaderEntry {
            cmdline: params.cmdline(),
        },
    ]
}

/// Render `/etc/dracut.conf.d/sigmaos.conf` text.
pub fn render_dracut_conf(modules: &[String]) -> String {
    format!(
        "# SigmaOS SUSE kernel profile — generated\n\
         add_dracutmodules+=({})\n",
        modules.join(" ")
    )
}

/// Render the zypper install command for a step.
pub fn render_zypper_step(packages: &[String]) -> String {
    format!("zypper --non-interactive install {}", packages.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_ro_default() {
        let p = kernel_params(
            "UUID=abcd-1234",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        assert_eq!(p.cmdline(), "root=UUID=abcd-1234 ro quiet splash");
    }

    #[test]
    fn param_validation() {
        assert!(matches!(
            kernel_params("", false, vec![]),
            Err(ProfileError::EmptyRoot)
        ));
        assert!(matches!(
            kernel_params("UUID=has space", false, vec![]),
            Err(ProfileError::BadRoot(_))
        ));
        assert!(matches!(
            kernel_params("UUID=x", false, vec!["bad param".into()]),
            Err(ProfileError::BadExtra(_))
        ));
    }

    #[test]
    fn install_plan_order() {
        let p = kernel_params(
            "UUID=x",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        let plan = install_plan(&p, &["btrfs".into()]);
        assert_eq!(plan.len(), 5);
        assert!(matches!(plan[0], InstallStep::ZypperInstall { .. }));
        assert!(matches!(plan[4], InstallStep::BootloaderEntry { .. }));
        if let InstallStep::BootloaderEntry { cmdline } = &plan[4] {
            assert_eq!(cmdline, "root=UUID=x ro quiet splash");
        }
    }

    #[test]
    fn dracut_conf_renders() {
        let conf = render_dracut_conf(&["btrfs".into(), "xfs".into()]);
        assert!(conf.contains("add_dracutmodules+=(btrfs xfs)"));
    }

    #[test]
    fn dracut_modules_cover_storage_fs() {
        for m in ["storage", "btrfs", "xfs", "ext4", "crypt", "lvm", "resume"] {
            assert!(DRACUT_MODULES.contains(&m), "missing {m}");
        }
    }

    #[test]
    fn packages_include_kernel_default_dracut() {
        for p in [
            "kernel-default",
            "kernel-headers",
            "dracut",
            "grub2",
            "kernel-firmware",
        ] {
            assert!(SUSE_KERNEL_PACKAGES.contains(&p), "missing {p}");
        }
    }

    #[test]
    fn flavors_cover_alternates() {
        for f in [
            "kernel-default",
            "kernel-azure",
            "kernel-rt",
            "kernel-vanilla",
        ] {
            assert!(KERNEL_FLAVORS.contains(&f), "missing {f}");
        }
    }
}
