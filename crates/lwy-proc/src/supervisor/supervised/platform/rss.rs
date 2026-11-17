use std::io;

pub(in crate::supervisor::supervised) fn group_rss(group: libc::pid_t) -> io::Result<u64> {
    let pids = members(group)?;
    let mut total = 0u64;
    for pid in pids {
        if !member(pid, group)? {
            continue;
        }
        // TASKINFO contains numbers only; never request BSDINFO's command/name strings.
        let mut task: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of_val(&task) as i32;
        let read = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTASKINFO,
                0,
                (&mut task as *mut libc::proc_taskinfo).cast(),
                size,
            )
        };
        if read != size {
            let error = io::Error::last_os_error();
            if read == 0 && error.raw_os_error() == Some(libc::ESRCH) {
                continue;
            }
            return Err(if read == 0 {
                error
            } else {
                io::ErrorKind::InvalidData.into()
            });
        }
        if member(pid, group)? {
            total = total
                .checked_add(task.pti_resident_size)
                .ok_or(io::ErrorKind::InvalidData)?;
        }
    }
    Ok(total)
}

pub(in crate::supervisor::supervised) fn quiescent(group: libc::pid_t) -> io::Result<bool> {
    let before = members(group)?;
    for &pid in &before {
        let mut task: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of_val(&task) as i32;
        let read = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTASKINFO,
                0,
                (&mut task as *mut libc::proc_taskinfo).cast(),
                size,
            )
        };
        if read == size {
            return Ok(false);
        }
        let error = io::Error::last_os_error();
        if read != 0 || error.raw_os_error() != Some(libc::ESRCH) {
            return Err(if read == 0 {
                error
            } else {
                io::ErrorKind::InvalidData.into()
            });
        }
    }
    // A member can fork and exit while an earlier numeric snapshot is traversed. Require
    // stable membership after proving every listed task exited, before releasing the leader.
    Ok(before == members(group)?)
}

fn members(group: libc::pid_t) -> io::Result<Vec<libc::pid_t>> {
    // proc_listpgrppids returns a count, not bytes (Apple libproc wrapper).
    let needed = unsafe { libc::proc_listpgrppids(group, std::ptr::null_mut(), 0) };
    if needed <= 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let count = (needed as usize)
        .checked_mul(2)
        .and_then(|n| n.checked_add(1))
        .ok_or(io::ErrorKind::InvalidData)?;
    let mut pids = Vec::<libc::pid_t>::new();
    pids.try_reserve_exact(count)
        .map_err(|_| io::ErrorKind::OutOfMemory)?;
    let bytes = count
        .checked_mul(std::mem::size_of::<libc::pid_t>())
        .and_then(|n| i32::try_from(n).ok())
        .ok_or(io::ErrorKind::InvalidData)?;
    // SAFETY: the buffer has capacity for bytes; libproc returns the initialized pid count.
    let read = unsafe { libc::proc_listpgrppids(group, pids.as_mut_ptr().cast(), bytes) };
    if read <= 0 || read as usize >= count {
        return Err(io::ErrorKind::InvalidData.into());
    }
    unsafe { pids.set_len(read as usize) };
    pids.sort_unstable();
    pids.dedup();
    pids.retain(|pid| *pid > 0);
    Ok(pids)
}

fn member(pid: libc::pid_t, group: libc::pid_t) -> io::Result<bool> {
    // SAFETY: numeric query only; exiting/reused pids are checked before and after sampling.
    let current = unsafe { libc::getpgid(pid) };
    if current < 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ESRCH) {
            return Ok(false);
        }
        return Err(error);
    }
    Ok(current == group)
}
