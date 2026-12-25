pub mod direct_contexts {
    //! Creates a Metal-backed [`crate::gpu::DirectContext`].

    use std::sync::Arc;

    use skia_bindings as sb;

    use crate::{
        gpu::{
            ContextOptions, DirectContext, ProgramCache,
            ganesh::program_cache::make_with_program_cache, mtl,
        },
        prelude::*,
    };

    /// Makes a [`DirectContext`] which uses Metal as the backend. The [`mtl::BackendContext`] contains a
    /// MTLDevice and MTLCommandQueue which should be used by the backend. These objects must
    /// have their own ref which will be released when the [`mtl::BackendContext`] is destroyed.
    /// Ganesh will take its own ref on the objects which will be released when the [`DirectContext`]
    /// is destroyed.
    pub fn make_metal<'a>(
        backend: &mtl::BackendContext,
        options: impl Into<Option<&'a ContextOptions>>,
    ) -> Option<DirectContext> {
        DirectContext::from_ptr(unsafe {
            sb::C_GrContext_MakeMetal(backend.native(), options.into().native_ptr_or_null())
        })
    }

    /// Like [`make_metal`], with a cache retained until the native context is destroyed.
    pub fn make_metal_with_program_cache<'a>(
        backend: &mtl::BackendContext,
        options: impl Into<Option<&'a ContextOptions>>,
        cache: Arc<dyn ProgramCache>,
    ) -> Option<DirectContext> {
        make_with_program_cache(options.into(), cache, |options| unsafe {
            sb::C_GrContext_MakeMetal(backend.native(), options)
        })
    }
}

pub mod contexts {
    //! Creates a [`crate::Context`] wrapping a Ganesh GPU backend with Metal.
    use skia_bindings as sb;

    use crate::{Context, ContextOptions, gpu::mtl, prelude::*};

    /// Creates a context wrapping a Ganesh GPU backend with Metal
    pub fn make_ganesh(backend: &mtl::BackendContext, options: &ContextOptions) -> Option<Context> {
        Context::from_ptr(unsafe {
            sb::C_SkContexts_MakeGaneshMetal(backend.native(), options.native())
        })
    }
}
