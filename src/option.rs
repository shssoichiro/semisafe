#[inline(always)]
pub const fn unwrap<T>(opt: Option<T>) -> T {
    #[cfg(debug_assertions)]
    {
        opt.unwrap()
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { opt.unwrap_unchecked() }
    }
}
