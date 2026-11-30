use super::*;
const IDENTITY: &str = r#"// prism-final-v1
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var<uniform> viewport: vec4<f32>;
@fragment fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return vec4(textureSample(scene,scene_sampler,uv).rgb,1.0);
}
"#;
#[test]
#[ignore = "GPU: experimental Prism artifact, resize, HUD and rollback"]
fn experimental_prism_final_contract() -> Result<()> {
    let atlas = Atlas::load(None, true)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (192, 128),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    let camera = Camera::new(&terrain);
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    renderer.prism_final = None;
    let baseline = renderer.capture_image()?;
    let candidate = crate::prism_postprocess::FinalPass::new(
        &renderer.device,
        renderer.format,
        renderer.size,
        IDENTITY,
    )?;
    renderer.prism_final = Some(candidate);
    let identity = renderer.capture_image()?;
    assert_eq!(
        baseline, identity,
        "passthrough must preserve orientation and color"
    );
    assert!(renderer.stereo.is_none());
    renderer.anaglyph = true;
    renderer.update_camera(&camera);
    assert_eq!(
        renderer
            .stereo
            .as_ref()
            .unwrap()
            .targets
            .as_ref()
            .unwrap()
            .size,
        (192, 128)
    );
    let stereo_pipeline = renderer.stereo.as_ref().unwrap().pipeline.clone();
    renderer.prism_final = None;
    let stereo_baseline = renderer.capture_image()?;
    renderer.prism_final = Some(crate::prism_postprocess::FinalPass::new(
        &renderer.device,
        renderer.format,
        renderer.size,
        IDENTITY,
    )?);
    assert_eq!(
        stereo_baseline,
        renderer.capture_image()?,
        "stereo composite must reach the final pass"
    );
    renderer.resize(256, 160);
    renderer.update_camera(&camera);
    assert_eq!(
        renderer
            .stereo
            .as_ref()
            .unwrap()
            .targets
            .as_ref()
            .unwrap()
            .size,
        (256, 160)
    );
    assert_eq!(renderer.stereo.as_ref().unwrap().pipeline, stereo_pipeline);
    renderer.resize(192, 128);
    renderer.anaglyph = false;
    renderer.update_camera(&camera);
    assert!(renderer.stereo.as_ref().unwrap().targets.is_none());
    let inverted = IDENTITY.replace(
        "textureSample(scene,scene_sampler,uv).rgb",
        "vec3(1.0)-textureSample(scene,scene_sampler,uv).rgb",
    );
    renderer.prism_final = Some(crate::prism_postprocess::FinalPass::new(
        &renderer.device,
        renderer.format,
        renderer.size,
        &inverted,
    )?);
    let effect = renderer.capture_image()?;
    assert_ne!(effect, baseline, "effect must execute on the real scene");
    let missing =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/nonexistent-prism-artifact.wgsl");
    assert!(renderer.install_prism_final(&missing).is_err());
    assert_eq!(
        effect,
        renderer.capture_image()?,
        "failed load must retain pipeline"
    );
    assert!(
        crate::prism_postprocess::FinalPass::new(
            &renderer.device,
            renderer.format,
            renderer.size,
            "// prism-final-v1\ninvalid"
        )
        .is_err()
    );
    assert_eq!(
        effect,
        renderer.capture_image()?,
        "failed validation must retain pipeline"
    );
    let mut hud = crate::hud::Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: &atlas.ui.glyph_widths,
    };
    hud.solid([0., 0., 32., 32.], [1., 0., 0.]);
    renderer.replace_ui(&hud.mesh, true);
    let hud_effect = renderer.capture_image()?;
    renderer.prism_final = None;
    let hud_baseline = renderer.capture_image()?;
    assert_eq!(
        hud_effect.get_pixel(8, 8),
        hud_baseline.get_pixel(8, 8),
        "HUD must remain outside the final pass"
    );
    renderer.prism_final = Some(crate::prism_postprocess::FinalPass::new(
        &renderer.device,
        renderer.format,
        renderer.size,
        IDENTITY,
    )?);
    renderer.resize(257, 129);
    renderer.update_camera(&camera);
    assert_eq!(renderer.capture_image()?.dimensions(), (257, 129));
    Ok(())
}
#[test]
#[ignore = "GPU: user-supplied Prism-converted local final artifact; set PRISM_TEST_FINAL"]
fn experimental_prism_local_pack() -> Result<()> {
    let path = std::env::var_os("PRISM_TEST_FINAL")
        .context("Set PRISM_TEST_FINAL to a converted local final WGSL artifact")?;
    let atlas = Atlas::load(None, true)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (320, 200),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    renderer.prism_final = None;
    let camera = Camera::new(&terrain);
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    let baseline = renderer.capture_image()?;
    renderer.install_prism_final(Path::new(&path))?;
    let converted = renderer.capture_image()?;
    assert_eq!(converted.dimensions(), baseline.dimensions());
    let changed = baseline
        .pixels()
        .zip(converted.pixels())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        changed > 100,
        "expected a visible final filter; changed only {changed} pixels"
    );
    assert!(converted.pixels().all(|p| p.0[3] == 255));
    let intensity: u64 = converted
        .pixels()
        .map(|p| u64::from(p.0[0]) + u64::from(p.0[1]) + u64::from(p.0[2]))
        .sum();
    assert!(
        intensity > 64000,
        "converted final produced an effectively black frame"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/screenshots/prism");
    std::fs::create_dir_all(&dir)?;
    baseline.save(dir.join("baseline.png"))?;
    converted.save(dir.join("local-pack-final.png"))?;
    println!(
        "Local shaderpack final changed {changed}/64000 pixels; captures: {}",
        dir.display()
    );
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "GPU: debug multi-pass graph, mipmaps, rollback and resize"]
fn debug_shader_graph_runs_all_stages() -> Result<()> {
    use crate::debug_shaders::{Candidate, Stage};
    let atlas = Atlas::load(None, false)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (192, 128),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    let camera = Camera::new(&terrain);
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    renderer.disable_debug_shaders();
    let baseline = renderer.capture_image()?;
    let invert = IDENTITY.replace(
        "textureSample(scene,scene_sampler,uv).rgb",
        "vec3(1.0)-textureSample(scene,scene_sampler,uv).rgb",
    );
    let mut candidate = Candidate {
        note: String::new(),
        dimension: None,
        terrain: None,
        stages: vec![
            Stage {
                name: "first".into(),
                source: invert.clone(),
                input: None,
                mipmaps: false,
            },
            Stage {
                name: "second".into(),
                source: invert,
                input: Some(0),
                mipmaps: false,
            },
        ],
    };
    renderer.install_debug_shaders(&candidate)?;
    assert_eq!(
        baseline,
        renderer.capture_image()?,
        "both inverse stages must run in order"
    );
    // A disconnected branch must not compile, allocate images or change pixels.
    // The final input skips it and its original index must be remapped correctly.
    candidate.stages.insert(
        0,
        Stage {
            name: "unused".into(),
            source: "intentionally invalid WGSL".into(),
            input: None,
            mipmaps: true,
        },
    );
    candidate.stages[2].input = Some(1);
    renderer.install_debug_shaders(&candidate)?;
    assert_eq!(
        baseline,
        renderer.capture_image()?,
        "unused branch changed the image"
    );
    renderer.resize(193, 129);
    renderer.update_camera(&camera);
    let pruned = renderer.capture_image()?;
    candidate.stages.remove(0);
    candidate.stages[1].input = Some(0);
    renderer.install_debug_shaders(&candidate)?;
    assert_eq!(
        pruned,
        renderer.capture_image()?,
        "pruned graph resize changed pixels"
    );

    renderer.resize(192, 128);
    renderer.update_camera(&camera);
    candidate.stages[1].source = IDENTITY.into();
    renderer.install_debug_shaders(&candidate)?;
    let inverted = renderer.capture_image()?;
    assert_ne!(baseline, inverted);
    candidate.stages[1].source = "invalid".into();
    assert!(renderer.install_debug_shaders(&candidate).is_err());
    assert_eq!(
        inverted,
        renderer.capture_image()?,
        "entire previous graph survives failed candidate"
    );
    candidate.stages[1].source = IDENTITY.replace(
        "textureSample(scene,scene_sampler,uv)",
        "textureSampleLevel(scene,scene_sampler,uv,2.0)",
    );
    candidate.stages[1].mipmaps = true;
    renderer.install_debug_shaders(&candidate)?;
    let mipped = renderer.capture_image()?;
    assert_ne!(
        mipped, inverted,
        "mip levels must contain generated image data"
    );
    let before_rejected_resize = renderer.capture_image()?;
    for size in [
        (renderer.device.limits().max_texture_dimension_2d + 1, 1),
        (u32::MAX, u32::MAX),
        (0, 1),
    ] {
        assert!(
            renderer
                .debug_pipeline
                .as_mut()
                .unwrap()
                .resize(&renderer.device, &renderer.queue, size,)
                .is_err()
        );
    }
    assert_eq!(
        before_rejected_resize,
        renderer.capture_image()?,
        "invalid resize must preserve existing images and bindings"
    );
    renderer.resize(193, 129);
    renderer.update_camera(&camera);
    assert_eq!(renderer.capture_image()?.dimensions(), (193, 129));
    renderer.disable_debug_shaders();
    assert!(renderer.debug_pipeline.is_none());
    let mut gui = crate::gui::Gui::new(true);
    gui.screen = crate::gui::Screen::VideoSettings;
    renderer.resize(640, 480);
    renderer.replace_ui(
        &gui.build((640, 480), [-1., -1.], &atlas.ui.glyph_widths, None),
        true,
    );
    renderer.snapshot(
        &camera,
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/screenshots/prism/debug-video-settings.png"),
    )?;
    gui.screen = crate::gui::Screen::Shaders;
    gui.debug_shaders.refresh()?;
    gui.debug_shaders.notice = "Select a ZIP, WGSL artifact or pipeline bundle".into();
    let mesh = gui.build((640, 480), [-1., -1.], &atlas.ui.glyph_widths, None);
    renderer.resize(640, 480);
    renderer.replace_ui(&mesh, true);
    renderer.snapshot(
        &camera,
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/screenshots/prism/debug-shaders-menu.png"),
    )?;
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "GPU/local pack: set OXIDE_TEST_SHADERPACK; requires built prism-cli"]
fn debug_shader_local_pack_runs() -> Result<()> {
    let path = std::env::var_os("OXIDE_TEST_SHADERPACK").context("Set OXIDE_TEST_SHADERPACK")?;
    let path = Path::new(&path);
    let dimension = std::env::var("OXIDE_TEST_SHADERPACK_DIMENSION")
        .map_or(Ok(0), |value| value.parse::<i8>())?;
    let candidate = crate::debug_shaders::load(path, dimension)?;
    println!("{}", candidate.note);
    for pass in &candidate.stages {
        println!("Available {} (mipmaps: {})", pass.name, pass.mipmaps);
    }
    let atlas = Atlas::load(None, true)?;
    let mut terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    terrain.lighting.dimension = dimension;
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (320, 200),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    let camera = Camera::new(&terrain);
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    renderer.disable_debug_shaders();
    let native = renderer.capture_image()?;
    renderer.install_debug_shaders(&candidate)?;
    let filtered = renderer.capture_image()?;
    let changed = native
        .pixels()
        .zip(filtered.pixels())
        .filter(|(a, b)| a != b)
        .count();
    println!("Local preview changed {changed}/64000 pixels (not full pack rendering)");
    if candidate.note.starts_with("Tone mapping only") {
        assert!(changed > 3200, "tone mapping must visibly change the scene");
        assert!(filtered.pixels().any(|p| p != filtered.get_pixel(0, 0)));
    }
    if candidate.stages.len() == 1 {
        assert!(candidate.note.contains("lighting/shadows unavailable"));
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/screenshots/prism");
    std::fs::create_dir_all(&output)?;
    let pack = path
        .file_stem()
        .context("Expected shaderpack name")?
        .to_string_lossy();
    native.save(output.join(format!("{pack}-world{dimension}-native.png")))?;
    filtered.save(output.join(format!("{pack}-world{dimension}-preview.png")))?;
    renderer.disable_debug_shaders();
    assert_eq!(renderer.capture_image()?, native);
    renderer.install_debug_shaders(&candidate)?;
    renderer.resize(321, 201);
    renderer.update_camera(&camera);
    assert_eq!(renderer.capture_image()?.dimensions(), (321, 201));
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "GPU/converter: requires built prism-cli; synthetic shaders only"]
fn debug_shader_samplers_keep_pixels() -> Result<()> {
    use std::io::Write;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/shaderpack-tests");
    std::fs::create_dir_all(&root)?;
    let path = root.join(format!("owned-sampler-routing-{}.zip", std::process::id()));
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&path)?);
    for name in ["composite1", "final"] {
        for (extension, source) in [
            ("vsh", "#version 120\nvarying vec2 uv;void main(){uv=gl_MultiTexCoord0.xy;gl_Position=ftransform();}".to_owned()),
            ("fsh", format!("#version 120\nuniform sampler2D colortex0;varying vec2 uv;\n#if 0\n/* DRAWBUFFERS:BAD */\n#else\n/* RENDERTARGETS:0 */\n#endif\nvec3 colorAt(sampler2D t,vec2 p){{return texture2D(t,p).rgb;}}\nvec3 forwarded(sampler2D t,vec2 p){{return colorAt(t,p);}}\nvoid main(){{{}=vec4(vec3(1)-forwarded(colortex0,uv),1);}}", if name == "final" { "gl_FragColor" } else { "gl_FragData[0]" })),
        ] {
            writer.start_file(format!("shaders/{name}.{extension}"), zip::write::SimpleFileOptions::default())?;
            writer.write_all(source.as_bytes())?;
        }
    }
    writer.finish()?;
    let loaded = crate::debug_shaders::load(&path, 0);
    let _ = std::fs::remove_file(path);
    let candidate = loaded?;
    assert_eq!(candidate.stages.len(), 2);
    assert_eq!(candidate.stages[1].input, Some(0));
    assert!(candidate.note.contains("0 disabled; 0 blocked"));
    let atlas = Atlas::load(None, false)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let camera = Camera::new(&terrain);
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (191, 127),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    renderer.disable_debug_shaders();
    let baseline = renderer.capture_image()?;
    renderer.install_debug_shaders(&candidate)?;
    assert_eq!(
        baseline,
        renderer.capture_image()?,
        "two imported inversions cancel"
    );
    renderer.resize(193, 129);
    renderer.update_camera(&camera);
    let resized = renderer.capture_image()?;
    renderer.disable_debug_shaders();
    assert_eq!(
        resized,
        renderer.capture_image()?,
        "imported graph remains equivalent after odd-size resize"
    );
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
#[ignore = "GPU/converter: requires built prism-cli; synthetic shaders only"]
fn debug_shader_zip_follows_settings() -> Result<()> {
    use crate::debug_shaders::{Entry, Menu};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/shaderpack-tests");
    std::fs::create_dir_all(&root)?;
    let path = root.join(format!(
        "owned-dimension-preview-{}.zip",
        std::process::id()
    ));
    let settings = path.with_extension("zip.options");
    let vertex = "#version 120\nvarying vec2 uv;void main(){uv=gl_MultiTexCoord0.xy;gl_Position=ftransform();}";
    let root_final = "#version 120\nuniform sampler2D gcolor;varying vec2 uv;\n\
        #define INVERT // [true false]\n\
        void main(){vec3 color=texture2D(gcolor,uv).rgb;\n\
        #ifdef INVERT\ncolor=vec3(1)-color;\n#endif\n\
        gl_FragColor=vec4(color,1);}";
    let nether_final = "#version 120\nvarying vec2 uv;void main(){gl_FragColor=vec4(uv.x,1,0,1);}";
    let effect = "#version 120\nvarying vec2 uv;\n/* DRAWBUFFERS:0 */\n\
        void main(){gl_FragData[0]=vec4(uv,0,1);}";
    {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path)?);
        for (name, body) in [
            ("shaders/final.vsh", vertex),
            ("shaders/final.fsh", root_final),
            ("shaders/composite.vsh", vertex),
            ("shaders/composite.fsh", effect),
            ("shaders/world-1/final.vsh", vertex),
            ("shaders/world-1/final.fsh", nether_final),
            (
                "shaders/shaders.properties",
                "screen=INVERT\nprofile.HIGH=INVERT !program.composite\n",
            ),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())?;
            zip.write_all(body.as_bytes())?;
        }
        zip.finish()?;
    }
    std::fs::write(
        &settings,
        r#"{"profile":"HIGH","options":{"INVERT":false}}"#,
    )?;
    let mut loader = Menu::default();
    let entry = Entry {
        name: "Owned dimension preview".into(),
        path: path.clone(),
    };
    let wait = |loader: &mut Menu| -> Result<_> {
        let started = std::time::Instant::now();
        loop {
            if let Some(result) = loader.poll() {
                return result.map_err(anyhow::Error::msg);
            }
            anyhow::ensure!(
                started.elapsed().as_secs() < 20,
                "Shader conversion did not finish"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    loader.start(entry);
    let (entry, overworld) = wait(&mut loader)?;
    loader.active = Some(entry.clone());
    loader.start(entry);
    loader.update_dimension(-1);
    let nether = wait(&mut loader).map(|(_, candidate)| candidate);
    std::fs::remove_file(&settings)?;
    std::fs::remove_file(&path)?;
    let nether = nether?;
    assert!(
        overworld.note.contains("1 disabled; 0 blocked"),
        "{}",
        overworld.note
    );
    assert_eq!(overworld.dimension, Some(0));
    assert_eq!(nether.dimension, Some(-1));

    let atlas = Atlas::load(None, false)?;
    let terrain = crate::terrain::Terrain::generate(173, (0, 0), 0);
    let camera = Camera::new(&terrain);
    let mut renderer = pollster::block_on(Renderer::new_with_backend(
        None,
        &Mesh::build(&terrain),
        &atlas,
        (191, 127),
        GraphicsBackend::Vulkan,
        false,
    ))?;
    renderer.set_environment(&terrain, 6000, 0., camera.position);
    renderer.update_camera(&camera);
    let baseline = renderer.capture_image()?;
    renderer.install_debug_shaders(&overworld)?;
    assert_eq!(renderer.capture_image()?, baseline);
    renderer.set_debug_dimension(-1);
    assert_eq!(renderer.capture_image()?, baseline);
    renderer.install_debug_shaders(&nether)?;
    assert_ne!(renderer.capture_image()?, baseline);
    renderer.set_debug_dimension(0);
    assert_eq!(renderer.capture_image()?, baseline);
    Ok(())
}
