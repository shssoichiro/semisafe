use std::slice::SliceIndex;

#[inline(always)]
pub fn get<T, I: SliceIndex<[T]>>(arr: &[T], index: I) -> &<I as SliceIndex<[T]>>::Output {
    #[cfg(debug_assertions)]
    {
        arr.get(index).expect("array index out of bounds")
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { arr.get_unchecked(index) }
    }
}

#[inline(always)]
pub fn get_mut<T, I: SliceIndex<[T]>>(
    arr: &mut [T],
    index: I,
) -> &mut <I as SliceIndex<[T]>>::Output {
    #[cfg(debug_assertions)]
    {
        arr.get_mut(index).expect("array index out of bounds")
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { arr.get_unchecked_mut(index) }
    }
}

#[inline(always)]
pub const fn split_at<T>(arr: &[T], index: usize) -> (&[T], &[T]) {
    #[cfg(debug_assertions)]
    {
        arr.split_at(index)
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { arr.split_at_unchecked(index) }
    }
}

#[inline(always)]
pub const fn split_at_mut<T>(arr: &mut [T], index: usize) -> (&mut [T], &mut [T]) {
    #[cfg(debug_assertions)]
    {
        arr.split_at_mut(index)
    }

    #[cfg(not(debug_assertions))]
    {
        unsafe { arr.split_at_mut_unchecked(index) }
    }
}
