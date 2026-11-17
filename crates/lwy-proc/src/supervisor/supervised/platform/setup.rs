use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;

use crate::{ResourceLimits, SupervisedError};

pub(in crate::supervisor::supervised) fn prepare(
    command: &mut Command,
    resources: ResourceLimits,
) -> Result<(), SupervisedError> {
    let mut limits = Vec::new();
    if let Some(cpu) = resources.cpu {
        limits.push((libc::RLIMIT_CPU, cpu.soft, cpu.hard));
    }
    if let Some(files) = resources.open_files {
        limits.push((libc::RLIMIT_NOFILE, files.0, files.0));
    }
    if let Some(core) = resources.core_dump {
        limits.push((libc::RLIMIT_CORE, core.0, core.0));
    }
    for (resource, soft, hard) in &limits {
        if *soft >= libc::RLIM_INFINITY || *hard >= libc::RLIM_INFINITY {
            return Err(SupervisedError::InvalidOptions);
        }
        let mut inherited = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: the platform writes only the initialized local rlimit.
        if unsafe { libc::getrlimit(*resource, &mut inherited) } != 0 {
            return Err(SupervisedError::Setup(io::Error::last_os_error()));
        }
        if *hard > inherited.rlim_max {
            // Do not rely on privilege to raise an inherited hard limit.
            return Err(SupervisedError::InvalidOptions);
        }
    }
    let fd_bound = descriptor_bound().map_err(SupervisedError::Setup)?;
    command.process_group(0);
    // SAFETY: only fixed syscalls and preallocated numeric data are used after fork: no
    // allocation, locking, environment access, formatting, callbacks or destructor execution.
    unsafe {
        command.pre_exec(move || {
            for fd in 3..fd_bound {
                if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) < 0 {
                    let error = io::Error::last_os_error();
                    if error.raw_os_error() != Some(libc::EBADF) {
                        return Err(error);
                    }
                }
            }
            for (resource, soft, hard) in &limits {
                let limit = libc::rlimit {
                    rlim_cur: *soft,
                    rlim_max: *hard,
                };
                if libc::setrlimit(*resource, &limit) != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
    Ok(())
}

fn descriptor_bound() -> io::Result<i32> {
    let mut maximum: libc::c_int = 0;
    let mut length = std::mem::size_of_val(&maximum);
    // SAFETY: the numeric sysctl writes only the local integer; no process content is read.
    let result = unsafe {
        libc::sysctlbyname(
            c"kern.maxfilesperproc".as_ptr(),
            (&mut maximum as *mut libc::c_int).cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    if length != std::mem::size_of_val(&maximum) || maximum < 3 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // Include descriptors retained above a subsequently lowered kernel/rlimit setting.
    // Query only fd numbers/types for this parent, never names, paths or file contents.
    let pid = unsafe { libc::getpid() };
    let needed =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    if needed <= 0 {
        return Err(io::Error::last_os_error());
    }
    let entry = std::mem::size_of::<libc::proc_fdinfo>();
    let count = (needed as usize / entry)
        .checked_mul(2)
        .and_then(|n| n.checked_add(1))
        .ok_or(io::ErrorKind::InvalidData)?;
    let mut fds: Vec<libc::proc_fdinfo> = Vec::new();
    fds.try_reserve_exact(count)
        .map_err(|_| io::ErrorKind::OutOfMemory)?;
    let bytes = i32::try_from(count.checked_mul(entry).ok_or(io::ErrorKind::InvalidData)?)
        .map_err(|_| io::ErrorKind::InvalidData)?;
    let read = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr().cast(),
            bytes,
        )
    };
    if read <= 0 {
        return Err(io::Error::last_os_error());
    }
    if read >= bytes || read as usize % entry != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // SAFETY: proc_pidinfo initialized exactly read/entry complete entries within capacity.
    unsafe { fds.set_len(read as usize / entry) };
    for fd in fds {
        maximum = maximum.max(
            fd.proc_fd
                .checked_add(1)
                .ok_or(io::ErrorKind::InvalidData)?,
        );
    }
    Ok(maximum)
}
