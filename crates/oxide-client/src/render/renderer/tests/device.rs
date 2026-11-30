//! Backends, the window surface and render scale.

use super::*;

#[test]
#[ignore = "GPU: scaled world targets and native-resolution HUD"]
fn world_resolution_keeps_hud() -> anyhow::Result<()> {
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 1);
    let mesh = Mesh::build(&terrain);
    let camera = Camera::new(&terrain);
    let atlas = Atlas::load(None, true)?;
    let size = (321, 241);
    let mut renderer = pollster::block_on(Renderer::new(None, &mesh, &atlas, size))?;
    renderer.set_clouds(false);
    renderer.animations = false;
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    let mut hud = crate::hud::Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: &atlas.ui.glyph_widths,
    };
    hud.solid([9., 13., 21., 15.], [1., 0., 1.]);
    renderer.replace_ui(&hud.mesh, true);
    renderer.update_water(&camera);
    renderer.update_camera(&camera);
    let native = renderer.capture_image()?;
    renderer.set_render_scale(70);
    renderer.update_camera(&camera);
    assert_eq!(renderer.stats.scaled_scene_size, Some((224, 168)));
    let scaled = renderer.capture_image()?;
    assert_eq!(scaled.dimensions(), size);
    assert_ne!(scaled, native);
    for x in 9..30 {
        for y in 13..28 {
            assert_eq!(scaled.get_pixel(x, y), native.get_pixel(x, y));
            assert_eq!(scaled.get_pixel(x, y).0, [255, 0, 255, 255]);
        }
    }
    renderer.resize(507, 299);
    renderer.update_camera(&camera);
    assert_eq!(renderer.stats.scaled_scene_size, Some((354, 209)));
    assert_eq!(renderer.capture_image()?.dimensions(), (507, 299));
    renderer.set_render_scale(100);
    assert!(renderer.scaled_scene.is_none());
    Ok(())
}

#[test]
#[ignore = "GPU: the sky keeps its place at reduced world resolution"]
fn world_resolution_keeps_sky() -> anyhow::Result<()> {
    use glam::Vec3;
    let atlas = Atlas::load(None, false)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let mut camera = Camera::new(&terrain);
    let mut renderer =
        pollster::block_on(Renderer::new(None, &Mesh::default(), &atlas, (640, 480)))?;
    renderer.set_clouds(false);
    // The noon sun overhead, then the fog band along the horizon.
    for (view, target) in [
        ("sun", Vec3::new(8.2, 200., 8.)),
        ("horizon", Vec3::new(60., 84., 8.)),
    ] {
        camera.look_at(Vec3::new(8., 80., 8.), target);
        renderer.set_environment(&terrain, 6000, 0., camera.position);
        renderer.set_render_scale(100);
        renderer.update_camera(&camera);
        let native = renderer.capture_image()?;
        for percent in [85, 70, 55] {
            renderer.set_render_scale(percent);
            renderer.update_camera(&camera);
            let scaled = renderer.capture_image()?;
            // Upscaling only softens edges. A sky drawn from the wrong rays
            // moves the sun and the horizon across the frame.
            let difference: u64 = native
                .pixels()
                .zip(scaled.pixels())
                .flat_map(|(a, b)| a.0.into_iter().zip(b.0))
                .map(|(a, b)| u64::from(a.abs_diff(b)))
                .sum();
            let mean = difference as f64 / f64::from(640 * 480 * 3);
            println!("{view} at {percent}%: mean channel difference {mean:.3}");
            assert!(mean < 1.5, "{view} at {percent}%: {mean:.3}");
        }
    }
    Ok(())
}

#[test]
fn backend_selection_honors_choices() {
    use wgpu::Backends as B;
    let enabled = B::DX12 | B::VULKAN | B::METAL | B::GL;
    assert_eq!(
        selected_backends(GraphicsBackend::Auto, None, enabled),
        enabled
    );
    assert_eq!(
        selected_backends(GraphicsBackend::Auto, Some(B::VULKAN), enabled),
        B::VULKAN
    );
    assert_eq!(
        selected_backends(GraphicsBackend::Dx12, Some(B::VULKAN), enabled),
        B::DX12
    );
    assert_eq!(
        selected_backends(GraphicsBackend::Vulkan, Some(B::DX12), enabled),
        B::VULKAN
    );
    assert_eq!(
        selected_backends(GraphicsBackend::OpenGl, Some(B::DX12), enabled),
        B::GL
    );
    assert!(selected_backends(GraphicsBackend::OpenGl, None, B::METAL).is_empty());
    assert!(selected_backends(GraphicsBackend::Dx12, None, B::METAL).is_empty());
}

#[test]
fn vulkan_recovery_keeps_other_choices() {
    use wgpu::Backends as B;
    let enabled = B::DX12 | B::VULKAN | B::GL;
    assert_eq!(
        startup_backends(GraphicsBackend::Auto, None, enabled, true),
        B::DX12 | B::GL
    );
    assert_eq!(
        startup_backends(GraphicsBackend::Vulkan, None, enabled, true),
        B::DX12 | B::GL
    );
    assert_eq!(
        startup_backends(
            GraphicsBackend::Auto,
            Some(B::VULKAN | B::GL),
            enabled,
            true,
        ),
        B::GL
    );
    assert_eq!(
        startup_backends(GraphicsBackend::Auto, Some(B::VULKAN), enabled, true),
        B::VULKAN
    );
    assert_eq!(
        startup_backends(GraphicsBackend::Vulkan, None, enabled, false),
        B::VULKAN
    );
    assert_eq!(
        startup_backends(GraphicsBackend::OpenGl, None, enabled, true),
        B::GL
    );
}

#[test]
fn windows_prefers_dx12() {
    use wgpu::Backends as B;
    assert_eq!(
        backend_order(true, B::DX12 | B::VULKAN),
        vec![B::DX12, B::VULKAN]
    );
    assert_eq!(
        backend_order(false, B::DX12 | B::VULKAN),
        vec![B::VULKAN, B::DX12]
    );
    assert_eq!(backend_order(true, B::VULKAN), vec![B::VULKAN]);
    assert_eq!(backend_order(true, B::DX12), vec![B::DX12]);
    assert_eq!(
        backend_order(true, B::DX12 | B::VULKAN | B::GL),
        vec![B::DX12, B::VULKAN, B::GL]
    );
    assert!(backend_order(true, B::empty()).is_empty());
}

#[test]
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[ignore = "native display/GPU: creates a hidden surface, presents and reconfigures at several sizes"]
fn surface_presents_and_reconfigures() -> Result<()> {
    use winit::{
        application::ApplicationHandler,
        event::WindowEvent,
        event_loop::{ActiveEventLoop, EventLoop},
        window::WindowId,
    };
    struct Probe {
        result: Result<()>,
    }
    impl ApplicationHandler for Probe {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            self.result = (|| -> Result<()> {
                let window = Arc::new(
                    event_loop.create_window(
                        Window::default_attributes()
                            .with_title("Oxide hidden acceptance probe")
                            .with_visible(false)
                            .with_inner_size(winit::dpi::PhysicalSize::new(640, 480)),
                    )?,
                );
                let atlas = Atlas::load(None, false)?;
                let terrain = crate::terrain::Terrain::empty();
                let camera = Camera::new(&terrain);
                let mut renderer = pollster::block_on(Renderer::new(
                    Some(window.clone()),
                    &Mesh::default(),
                    &atlas,
                    (640, 480),
                ))?;
                let mut settings = crate::settings::Settings::default();
                for vsync in [false, true] {
                    settings.vsync = vsync;
                    renderer.configure_options(&settings);
                    renderer.draw(&camera, false)?;
                }
                for (width, height) in [(640, 480), (1280, 720), (320, 640), (640, 480)] {
                    let _ = window.request_inner_size(winit::dpi::PhysicalSize::new(width, height));
                    renderer.resize(width, height);
                    renderer.draw(&camera, false)?;
                    renderer.resize(0, 0);
                    assert_eq!(renderer.size, (width, height));
                }
                renderer.clear_world();
                renderer.draw(&camera, false)?;
                println!(
                    "NATIVE SURFACE VERIFIED: {}x{} monitor scale {}, VSync toggle/resize/minimized guard/present/clear",
                    window.inner_size().width,
                    window.inner_size().height,
                    window.scale_factor()
                );
                Ok(())
            })();
            event_loop.exit();
        }
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }
    let mut builder = EventLoop::builder();
    #[cfg(target_os = "linux")]
    {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_any_thread(true);
        match std::env::var("OXIDE_TEST_DISPLAY").as_deref() {
            Ok("wayland") => {
                winit::platform::wayland::EventLoopBuilderExtWayland::with_wayland(&mut builder);
            }
            _ => {
                builder.with_x11();
            }
        }
    }
    #[cfg(target_os = "windows")]
    winit::platform::windows::EventLoopBuilderExtWindows::with_any_thread(&mut builder, true);
    let event_loop = builder.build()?;
    let mut probe = Probe { result: Ok(()) };
    event_loop.run_app(&mut probe)?;
    probe.result
}

#[test]
fn surface_format_is_eight_bit() {
    use wgpu::TextureFormat::{
        Bgra8Unorm, Bgra8UnormSrgb, Rgb10a2Unorm, Rgba8Unorm, Rgba8UnormSrgb, Rgba16Float,
    };
    // HDR-capable compositors can list a float or 10-bit format first.
    assert_eq!(
        setup::surface_formats(
            &[Rgba16Float, Rgb10a2Unorm, Bgra8UnormSrgb, Bgra8Unorm],
            true
        ),
        Some((Bgra8Unorm, Bgra8Unorm))
    );
    assert_eq!(
        setup::surface_formats(&[Rgba8UnormSrgb, Rgba8Unorm, Bgra8Unorm], false),
        Some((Rgba8Unorm, Rgba8Unorm))
    );
    assert_eq!(
        setup::surface_formats(&[Rgba16Float, Bgra8UnormSrgb], true),
        Some((Bgra8UnormSrgb, Bgra8Unorm))
    );
    assert_eq!(
        setup::surface_formats(&[Bgra8UnormSrgb, Rgba16Float], false),
        Some((Rgba16Float, Rgba16Float))
    );
    assert_eq!(setup::surface_formats(&[Bgra8UnormSrgb], false), None);
}
