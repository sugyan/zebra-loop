//! Lists of ids turned into one flag per id.

/// What is wrong with a list of ids.
pub(crate) enum IdError {
    /// The id is not below the number of ids.
    OutOfRange(usize),
    /// The id is listed more than once.
    Twice(usize),
}

/// One flag for each of `len` ids, true for those in `ids`. The order of the
/// list does not matter.
pub(crate) fn flags(len: usize, ids: &[usize]) -> Result<Vec<bool>, IdError> {
    let mut flags = vec![false; len];
    for &id in ids {
        let flag = flags.get_mut(id).ok_or(IdError::OutOfRange(id))?;
        if std::mem::replace(flag, true) {
            return Err(IdError::Twice(id));
        }
    }
    Ok(flags)
}

/// The ids of the flags that are true, ascending.
pub(crate) fn ids(flags: &[bool]) -> impl Iterator<Item = usize> {
    flags
        .iter()
        .enumerate()
        .filter_map(|(id, &flag)| flag.then_some(id))
}
