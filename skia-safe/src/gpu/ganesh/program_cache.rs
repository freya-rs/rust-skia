use crate::Data;

#[cfg(any(feature = "gl", feature = "metal", feature = "vulkan", test))]
pub(crate) use adapter::make_with_program_cache;

/// Application-provided storage for Ganesh shader and pipeline data.
///
/// The backend defines the key and data formats. Keep entries separate for incompatible backends
/// and drivers. Callbacks run synchronously inside Skia and should avoid blocking I/O.
pub trait ProgramCache: Send + Sync + 'static {
    /// Returns the cached data for `key` or `None` for a cache miss.
    fn load(&self, key: &[u8]) -> Option<Data>;

    /// Saves the data for `key`.
    fn store(&self, key: &[u8], data: &[u8]);
}

#[cfg(any(feature = "gl", feature = "metal", feature = "vulkan", test))]
mod adapter {
    use std::{
        ffi::c_void,
        panic::{AssertUnwindSafe, catch_unwind},
        ptr, slice,
        sync::Arc,
    };

    use skia_bindings as sb;

    use crate::{
        Data,
        gpu::{DirectContext, ProgramCache},
        prelude::*,
    };

    pub(crate) fn make_with_program_cache<F>(
        options: Option<&crate::gpu::ContextOptions>,
        cache: Arc<dyn ProgramCache>,
        make: F,
    ) -> Option<DirectContext>
    where
        F: FnOnce(*const sb::GrContextOptions) -> *mut sb::GrDirectContext,
    {
        unsafe extern "C" fn make_context<F>(
            context: *mut c_void,
            options: *const sb::GrContextOptions,
        ) -> *mut sb::GrDirectContext
        where
            F: FnOnce(*const sb::GrContextOptions) -> *mut sb::GrDirectContext,
        {
            unsafe { &mut *context.cast::<Option<F>>() }
                .take()
                .map_or(ptr::null_mut(), |make| make(options))
        }

        let mut factory = Some(make);
        DirectContext::from_ptr(unsafe {
            sb::C_GrDirectContext_MakeWithProgramCache(
                options.native_ptr_or_null(),
                Box::into_raw(Box::new(cache)).cast(),
                Some(load),
                Some(store),
                Some(drop_cache),
                (&mut factory as *mut Option<F>).cast(),
                Some(make_context::<F>),
            )
        })
    }

    unsafe fn bytes<'a>(pointer: *const u8, length: usize) -> &'a [u8] {
        if length == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(pointer, length) }
        }
    }

    unsafe extern "C" fn load(
        cache: *mut c_void,
        key: *const u8,
        key_length: usize,
    ) -> *mut sb::SkData {
        catch_unwind(AssertUnwindSafe(|| {
            let cache = unsafe { &*cache.cast::<Arc<dyn ProgramCache>>() };
            let key = unsafe { bytes(key, key_length) };
            cache.load(key).map_or(ptr::null_mut(), Data::into_ptr)
        }))
        .unwrap_or(ptr::null_mut())
    }

    unsafe extern "C" fn store(
        cache: *mut c_void,
        key: *const u8,
        key_length: usize,
        data: *const u8,
        data_length: usize,
    ) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let cache = unsafe { &*cache.cast::<Arc<dyn ProgramCache>>() };
            let (key, data) = unsafe { (bytes(key, key_length), bytes(data, data_length)) };
            cache.store(key, data);
        }));
    }

    unsafe extern "C" fn drop_cache(cache: *mut c_void) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(cache.cast::<Arc<dyn ProgramCache>>()) });
        }));
    }
}

#[cfg(test)]
mod tests {
    use std::{ptr, sync::Arc};

    use skia_bindings as sb;

    use crate::{
        Data,
        gpu::{
            ContextOptions,
            ganesh::program_cache::{ProgramCache, make_with_program_cache},
        },
    };

    struct EmptyCache;

    impl ProgramCache for EmptyCache {
        fn load(&self, _key: &[u8]) -> Option<Data> {
            None
        }

        fn store(&self, _key: &[u8], _data: &[u8]) {}
    }

    #[test]
    fn cache_outlives_context_options_and_context_clones() {
        let cache = Arc::new(EmptyCache);
        let context = make_with_program_cache(
            Some(&ContextOptions::default()),
            cache.clone(),
            |options| unsafe { sb::C_GrDirectContext_MakeMock(options) },
        )
        .unwrap();
        let clone = context.clone();
        drop(context);
        assert_eq!(Arc::strong_count(&cache), 2);
        drop(clone);
        assert_eq!(Arc::strong_count(&cache), 1);
    }

    #[test]
    fn failed_factory_releases_cache() {
        let cache = Arc::new(EmptyCache);
        assert!(make_with_program_cache(None, cache.clone(), |_| ptr::null_mut()).is_none());
        assert_eq!(Arc::strong_count(&cache), 1);
    }
}
