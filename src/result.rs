#[inline(always)]
pub fn unwrap<T, E: std::fmt::Debug>(res: Result<T, E>) -> T {
    #[cfg(debug_assertions)]
    {
        res.unwrap()
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { res.unwrap_unchecked() }
    }
}
