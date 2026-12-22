//! Limit für offene Dateien. macOS startet Apps mit 256, jede Kachel braucht mehrere (PTY, Pipes, Sockets): Mit vielen
//! Sessions schlägt sonst jeder weitere Start mit „Too many open files“ fehl.
//!
//! The processes in the tiles inherit the raised limit on purpose. It is only a ceiling: a program that got along with 256
//! files opens no more than before. The known trap, `select()` with descriptors from 1024 up, needs more than 1024 open
//! files, and such a program would have failed at 256 already. The hard limit is never touched, so every process can still
//! set its own soft limit (`ulimit -n`).

/// Mehr nimmt macOS bei unbegrenztem Hard-Limit nicht sicher an (`OPEN_MAX`).
#[cfg(unix)]
const WANTED: libc::rlim_t = 10_240;

/// Hebt das Soft-Limit auf `WANTED` an, höchstens bis zum Hard-Limit, und senkt es nie. Gibt das geltende Limit zurück.
#[cfg(unix)]
pub fn raise_open_file_limit() -> std::io::Result<u64> {
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: `limit` ist ein gültiger, exklusiv geliehener `rlimit`.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let wanted = WANTED.min(limit.rlim_max);
    if limit.rlim_cur < wanted {
        limit.rlim_cur = wanted;
        // SAFETY: wie oben, gelesen wird nur `limit`.
        if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(limit.rlim_cur)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn current() -> libc::rlimit {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: gültiger Zeiger auf einen lokalen Wert.
        assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) }, 0);
        limit
    }

    #[test]
    fn raises_a_low_limit_and_keeps_a_higher_one() {
        let mut low = current();
        low.rlim_cur = 256;
        // SAFETY: gültiger Zeiger; 256 reicht den übrigen Tests, bis die Anhebung gleich folgt.
        assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &low) }, 0);
        let raised = raise_open_file_limit().expect("limit can be raised");
        assert_eq!(raised, WANTED.min(low.rlim_max));
        assert_eq!(current().rlim_cur, raised);
        assert_eq!(raise_open_file_limit().expect("second call"), raised);
    }
}
