pub mod direct_contexts {
    //! Creates a GL-backed [`crate::gpu::DirectContext`].
    use std::sync::Arc;

    use skia_bindings as sb;

    use crate::{
        gpu::{
            ContextOptions, DirectContext, ProgramCache,
            ganesh::program_cache::make_with_program_cache, gl,
        },
        prelude::*,
    };

    /// Creates a [`DirectContext`] for a backend context. The [`gl::Interface`] must be non-null.
    pub fn make_gl<'a>(
        interface: impl Into<gl::Interface>,
        options: impl Into<Option<&'a ContextOptions>>,
    ) -> Option<DirectContext> {
        DirectContext::from_ptr(unsafe {
            sb::C_GrDirectContext_MakeGL(
                interface.into().into_ptr(),
                options.into().native_ptr_or_null(),
            )
        })
    }

    /// Creates a GL context that retains `cache` until the native context is destroyed.
    pub fn make_gl_with_program_cache<'a>(
        interface: impl Into<gl::Interface>,
        options: impl Into<Option<&'a ContextOptions>>,
        cache: Arc<dyn ProgramCache>,
    ) -> Option<DirectContext> {
        let interface = interface.into();
        make_with_program_cache(options.into(), cache, |options| unsafe {
            sb::C_GrDirectContext_MakeGL(interface.into_ptr(), options)
        })
    }
}

pub mod contexts {
    //! Creates a [`crate::Context`] wrapping a Ganesh GPU backend with OpenGL.
    use skia_bindings as sb;

    use crate::{Context, ContextOptions, gpu::gl, prelude::*};

    /// Creates a context wrapping a Ganesh GPU backend with OpenGL
    pub fn make_ganesh(
        interface: impl Into<gl::Interface>,
        options: &ContextOptions,
    ) -> Option<Context> {
        Context::from_ptr(unsafe {
            sb::C_SkContexts_MakeGaneshGL(interface.into().into_ptr(), options.native())
        })
    }
}
