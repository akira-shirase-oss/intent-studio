//! Process hardening for the deployed binaries (D-011).
//!
//! The asset worker and the server run as the same user, and a dumpable
//! process hands every same-uid reader its `/proc/<pid>/environ` — the
//! database URL, the operator hash — plus its ptrace and `/proc/<pid>/mem`
//! surface. Going non-dumpable closes all of it to anyone but root. Off
//! Linux the flag does not exist: the guarantee is a no-op so a development
//! server still runs, while [`probe_dumpable`] refuses honestly instead of
//! pretending a state it cannot read.

/// The hardening guarantee could not be established — the caller refuses to
/// run rather than serve without it.
#[derive(Debug, thiserror::Error)]
pub enum HardenError {
    /// `prctl(PR_SET_DUMPABLE)` or `prctl(PR_GET_DUMPABLE)` failed.
    #[cfg(target_os = "linux")]
    #[error("prctl dumpable flag: {0}")]
    Dumpable(#[source] rustix::io::Errno),
    /// The dumpable flag does not exist on this platform.
    #[error("the dumpable flag is Linux-only")]
    Unsupported,
}

/// Process-level hardening that must hold before the first byte is read:
/// non-dumpable on Linux, a no-op elsewhere. A failure means the guarantee
/// did not take — refuse to run.
///
/// # Errors
/// [`HardenError::Dumpable`] when `prctl` refuses; never off Linux.
pub fn harden_process() -> Result<(), HardenError> {
    #[cfg(target_os = "linux")]
    {
        deny_dumpable()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(())
    }
}

/// What `intent-server probe-dumpable` prints: the kernel's dumpable state
/// as a debug string (Linux), or an [`HardenError::Unsupported`] refusal
/// where the flag does not exist — a probe that cannot answer must not
/// pretend one.
///
/// # Errors
/// [`HardenError::Dumpable`] when `prctl(PR_GET_DUMPABLE)` refuses, or
/// [`HardenError::Unsupported`] off Linux.
pub fn probe_dumpable() -> Result<String, HardenError> {
    #[cfg(target_os = "linux")]
    {
        Ok(format!(
            "{:?}",
            rustix::process::dumpable_behavior().map_err(HardenError::Dumpable)?
        ))
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(HardenError::Unsupported)
    }
}

#[cfg(target_os = "linux")]
fn deny_dumpable() -> Result<(), HardenError> {
    rustix::process::set_dumpable_behavior(rustix::process::DumpableBehavior::NotDumpable)
        .map_err(HardenError::Dumpable)
}

#[cfg(test)]
mod tests {
    /// Deleting the `harden_process()` call in `main` cannot be seen by a
    /// test that only exercises the function — the shipped-binary proof in
    /// `intent-server/tests/confinement.rs` covers that. This proves the
    /// function itself flips the flag.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_process_goes_non_dumpable() {
        // There is no `Dumpable:` line in /proc/self/status — the flag
        // answers only to PR_GET_DUMPABLE.
        super::deny_dumpable().unwrap();
        assert_eq!(
            super::probe_dumpable().unwrap(),
            "NotDumpable",
            "the flag did not go non-dumpable"
        );
    }

    /// The probe is honest off Linux: an `Unsupported` refusal, never a
    /// fabricated state.
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn the_probe_refuses_off_linux() {
        assert!(matches!(
            super::probe_dumpable(),
            Err(super::HardenError::Unsupported)
        ));
    }
}
