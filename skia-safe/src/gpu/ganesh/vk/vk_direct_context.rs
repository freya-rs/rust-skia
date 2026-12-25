pub mod direct_contexts {
    //! Creates a Vulkan-backed [`crate::gpu::DirectContext`].
    use std::sync::Arc;

    use skia_bindings as sb;

    use crate::{
        gpu::{
            ContextOptions, DirectContext, ProgramCache,
            ganesh::program_cache::make_with_program_cache, vk,
        },
        prelude::*,
    };

    /// The Vulkan context ([`vk::Queue`], [`vk::Device`], [`vk::Instance`]) must be kept alive
    /// until the returned [`DirectContext`] is destroyed. This also means that any objects
    /// created with this [`DirectContext`] (e.g. [`crate::Surface`]s, [`crate::Image`]s, etc.)
    /// must also be released as they may hold refs on the [`DirectContext`]. Once all these
    /// objects and the [`DirectContext`] are released, then it is safe to delete the vulkan
    /// objects.
    pub fn make_vulkan<'a>(
        backend_context: &vk::BackendContext,
        options: impl Into<Option<&'a ContextOptions>>,
    ) -> Option<DirectContext> {
        unsafe {
            let end_resolving = backend_context.begin_resolving();
            let context = DirectContext::from_ptr(sb::C_GrDirectContexts_MakeVulkan(
                backend_context.native.as_ptr() as _,
                options.into().native_ptr_or_null(),
            ));
            drop(end_resolving);
            context
        }
    }

    /// Like [`make_vulkan`], with a cache retained until the native context is destroyed.
    pub fn make_vulkan_with_program_cache<'a>(
        backend_context: &vk::BackendContext,
        options: impl Into<Option<&'a ContextOptions>>,
        cache: Arc<dyn ProgramCache>,
    ) -> Option<DirectContext> {
        let _resolving = unsafe { backend_context.begin_resolving() };
        make_with_program_cache(options.into(), cache, |options| unsafe {
            sb::C_GrDirectContexts_MakeVulkan(backend_context.native.as_ptr() as _, options)
        })
    }
}

pub mod contexts {
    //! Creates a [`crate::Context`] wrapping a Ganesh GPU backend with Vulkan.
    use skia_bindings as sb;

    use crate::{Context, ContextOptions, gpu::vk, prelude::*};

    /// Creates a context wrapping a Ganesh GPU backend with Vulkan
    pub fn make_ganesh(
        backend_context: &vk::BackendContext,
        options: &ContextOptions,
    ) -> Option<Context> {
        unsafe {
            let end_resolving = backend_context.begin_resolving();
            let context = Context::from_ptr(sb::C_SkContexts_MakeGaneshVulkan(
                backend_context.native.as_ptr() as _,
                options.native(),
            ));
            drop(end_resolving);
            context
        }
    }
}
