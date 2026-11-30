//! Build the explicit Prism import contract for the terrain-only renderer.
use super::PackOptions;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    process::Command,
};

const PROGRAMS: [&str; 8] = [
    "shadow",
    "gbuffers_terrain",
    "gbuffers_water",
    "composite",
    "composite1",
    "composite2",
    "composite3",
    "final",
];
const ATTRIBUTES: [(&str, &str); 5] = [
    ("position", "vec4"),
    ("vertexNormal", "vec3"),
    ("vertexColor", "vec4"),
    ("texcoord0", "vec4"),
    ("lightcoord", "vec4"),
];

pub const SHADOW_DEPTH: &str = "shadow_depth";
pub const SHADOW_RAW: &str = "shadow_raw";
pub const OPAQUE_DEPTH: &str = "opaque_depth_raw";
pub const SCENE_DEPTH: &str = "scene_depth_raw";
pub const SURFACE: &str = "surface";

pub(crate) struct Program {
    pub info: Value,
    pub vertex: String,
    pub fragment: String,
    pub sampling: ColorSampling,
}

pub(crate) struct ColorSampling {
    pub mipmaps: BTreeSet<String>,
    pub linear: BTreeSet<String>,
}

pub(crate) struct Pack {
    pub programs: Vec<Program>,
    pub formats: BTreeMap<String, String>,
    pub loaded_outputs: BTreeMap<String, String>,
    pub shadow: Shadow,
    pub noise_size: u32,
    pub smoothing: Smoothing,
}

pub(crate) struct Smoothing {
    pub eye: f32,
    pub wet: f32,
    pub dry: f32,
}

pub(crate) struct Shadow {
    pub size: u32,
    pub distance: f32,
    pub interval: f32,
    pub sun_rotation: f32,
    pub fov: Option<f32>,
    pub draw_terrain: bool,
    pub draw_translucent: bool,
    pub cull_terrain: bool,
    pub mipmaps: BTreeSet<String>,
    pub linear: BTreeSet<String>,
}

fn run(command: &mut Command) -> Result<()> {
    let result = command.output().context("Starting Prism compiler")?;
    ensure!(
        result.status.success(),
        "Prism compilation failed: {}",
        String::from_utf8_lossy(&result.stderr).trim()
    );
    Ok(())
}

impl Pack {
    pub(super) fn load(
        cli: &Path,
        archive: &Path,
        work: &Path,
        dimension: i8,
        options: &PackOptions,
    ) -> Result<Self> {
        let report_path = work.join("plan.json");
        let mut command = Command::new(cli);
        command
            .arg("pack-plan")
            .arg(archive)
            .arg("--output")
            .arg(&report_path);
        options.apply(&mut command);
        run(&mut command)?;
        // The detailed plan contains every source directory, including programs outside
        // this host contract. Limit the amount read back from the compiler.
        use std::io::Read;
        let mut plan = Vec::new();
        std::fs::File::open(report_path)?
            .take(32 * 1024 * 1024 + 1)
            .read_to_end(&mut plan)?;
        ensure!(plan.len() <= 32 * 1024 * 1024, "Prism plan exceeds 32 MiB");
        let report: Value = serde_json::from_slice(&plan)?;
        let (manifest, sampling, shadow, noise_size, smoothing, loaded_outputs) =
            contract(&report, dimension, options)?;
        let spec = work.join("import.json");
        std::fs::write(&spec, serde_json::to_vec(&manifest)?)?;
        let output = work.join("linked");
        run(Command::new(cli)
            .arg("pack-import")
            .arg(archive)
            .arg(spec)
            .arg(&output))?;
        let reflection: Value = serde_json::from_str(&super::text(&output.join("manifest.json"))?)?;
        ensure!(
            reflection["abi"] == "prism-explicit-pack-v1",
            "Unexpected Prism pipeline ABI"
        );
        ensure!(
            reflection["attachments"] == manifest["attachments"],
            "Prism changed attachment formats"
        );
        let passes = reflection["passes"]
            .as_array()
            .context("Missing linked programs")?;
        let expected = manifest["passes"]
            .as_array()
            .context("Missing planned programs")?;
        ensure!(
            passes.len() == expected.len(),
            "Prism returned an incomplete program set"
        );
        let programs = passes
            .iter()
            .zip(expected)
            .zip(sampling)
            .enumerate()
            .map(|(index, ((info, expected), sampling))| {
                for field in ["name", "reads", "writes"] {
                    ensure!(
                        info[field] == expected[field],
                        "Prism changed the planned program {field}"
                    );
                }
                Ok(Program {
                    info: info.clone(),
                    vertex: super::text(&output.join(format!("pass-{index}.vert.wgsl")))?,
                    fragment: super::text(&output.join(format!("pass-{index}.frag.wgsl")))?,
                    sampling,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            programs,
            formats: serde_json::from_value(reflection["attachments"].clone())?,
            loaded_outputs,
            shadow,
            noise_size,
            smoothing,
        })
    }
}

fn color_slot(name: &str) -> Option<usize> {
    [
        "gcolor",
        "gdepth",
        "gnormal",
        "composite",
        "gaux1",
        "gaux2",
        "gaux3",
        "gaux4",
    ]
    .iter()
    .position(|alias| *alias == name)
    .or_else(|| name.strip_prefix("colortex")?.parse().ok())
    .filter(|&index| index < 8)
}

fn color_format(value: &Value) -> Result<&'static str> {
    Ok(match value.as_str() {
        None | Some("RGBA8" | "RGB8") => "rgba8unorm",
        // WebGPU lacks RGB16 render targets. Keep four channels and use the
        // guaranteed float render format so the lighting chain can store HDR.
        Some("RGB16" | "RGBA16" | "RGBA16F" | "RGB16F") => "rgba16float",
        Some("R11F_G11F_B10F") => "rg11b10ufloat",
        Some(other) => bail!("Unsupported Prism color format {other}"),
    })
}

fn constant<'a>(directory: &'a Value, name: &str) -> &'a Value {
    &directory["pack_constant_winners"][name]["declaration"]["value"]
}

type Contract = (
    Value,
    Vec<ColorSampling>,
    Shadow,
    u32,
    Smoothing,
    BTreeMap<String, String>,
);

fn contract(report: &Value, dimension: i8, options: &PackOptions) -> Result<Contract> {
    ensure!(
        report["schema"] == "prism-pack-plan-v1",
        "Unexpected Prism plan ABI"
    );
    let directories = report["directories"]
        .as_array()
        .context("Missing pack directories")?;
    let empty = Value::Null;
    let find_directory = |name: &str| {
        directories
            .iter()
            .find(|directory| directory["directory"] == name)
            .unwrap_or(&empty)
    };
    let selector = format!("world{dimension}");
    let selected = find_directory(&selector);
    let directory = if selected.is_null() && dimension == 0 {
        find_directory("")
    } else {
        selected
    };
    ensure!(
        !directory.is_null(),
        "Terrain pipeline has no {selector} program directory"
    );
    let setting = |name| constant(directory, name);
    let flag = |name| setting(name).as_bool().unwrap_or(false);
    let shadow_properties = &report["shadow_properties"];
    let shadow = Shadow {
        size: setting("shadowMapResolution")
            .as_u64()
            .unwrap_or(1024)
            .try_into()?,
        distance: setting("shadowDistance").as_f64().unwrap_or(120.) as f32,
        interval: setting("shadowIntervalSize").as_f64().unwrap_or(0.) as f32,
        sun_rotation: setting("sunPathRotation").as_f64().unwrap_or(0.) as f32,
        fov: setting("shadowMapFov").as_f64().map(|fov| fov as f32),
        draw_terrain: shadow_properties["enabled"].as_bool().unwrap_or(true)
            && shadow_properties["terrain"].as_bool().unwrap_or(true),
        draw_translucent: shadow_properties["enabled"].as_bool().unwrap_or(true)
            && shadow_properties["translucent"].as_bool().unwrap_or(true),
        cull_terrain: shadow_properties["culling"] != "disabled",
        mipmaps: [
            (SHADOW_DEPTH, flag("shadowtex0Mipmap")),
            (SHADOW_RAW, flag("shadowtex1Mipmap")),
            ("shadowcolor0", flag("shadowcolor0Mipmap")),
            ("shadowcolor1", flag("shadowcolor1Mipmap")),
        ]
        .into_iter()
        .filter_map(|(name, enabled)| enabled.then_some(name.into()))
        .collect(),
        linear: [
            (
                SHADOW_DEPTH,
                flag("shadowHardwareFiltering") || flag("shadowHardwareFiltering0"),
            ),
            (SHADOW_RAW, !flag("shadowtex1Nearest")),
            ("shadowcolor0", !flag("shadowcolor0Nearest")),
            ("shadowcolor1", !flag("shadowcolor1Nearest")),
        ]
        .into_iter()
        .filter_map(|(name, enabled)| enabled.then_some(name.into()))
        .collect(),
    };
    let half_life = |name, fallback| setting(name).as_f64().unwrap_or(fallback) as f32 * 0.1;
    let smoothing = Smoothing {
        eye: half_life("eyeBrightnessHalflife", 10.),
        wet: half_life("wetnessHalflife", 600.),
        dry: half_life("drynessHalflife", 200.),
    };
    let noise_size = setting("noiseTextureResolution")
        .as_u64()
        .unwrap_or(64)
        .try_into()?;
    let mut formats = BTreeMap::from([
        ("atlas".into(), "rgba8unorm"),
        ("normals".into(), "rgba8unorm"),
        ("specular".into(), "rgba8unorm"),
        ("lightmap".into(), "rgba8unorm"),
        ("noisetex".into(), "rgba8unorm"),
        ("shadowcolor0".into(), "rgba8unorm"),
        ("shadowcolor1".into(), "rgba8unorm"),
        (SHADOW_DEPTH.into(), "depth32float"),
        (SHADOW_RAW.into(), "r32float"),
        (OPAQUE_DEPTH.into(), "r32float"),
        (SCENE_DEPTH.into(), "r32float"),
        (SURFACE.into(), "rgba8unorm"),
    ]);
    let mut external = BTreeSet::from([
        "atlas".into(),
        "normals".into(),
        "specular".into(),
        "lightmap".into(),
        "noisetex".into(),
        SHADOW_DEPTH.into(),
        SHADOW_RAW.into(),
        OPAQUE_DEPTH.into(),
        SCENE_DEPTH.into(),
    ]);
    let mut latest = Vec::new();
    let mut color_formats = Vec::new();
    for index in 0..8 {
        let name = format!("color{index}_clear");
        let format = color_format(constant(directory, &format!("colortex{index}Format")))?;
        color_formats.push(format);
        formats.insert(name.clone(), format);
        external.insert(name.clone());
        latest.push(name);
    }
    let find_program = |directory: &Value, name: &str| -> Option<Value> {
        directory["programs"]
            .as_array()?
            .iter()
            .find(|p| p["name"] == name)
            .cloned()
    };
    let mut passes = Vec::new();
    let mut loaded_outputs = BTreeMap::new();
    let mut sampling = Vec::new();
    let mut after: Option<&str> = None;
    for name in PROGRAMS {
        let entry = find_program(directory, name);
        if matches!(
            name,
            "gbuffers_water" | "composite" | "composite2" | "composite3"
        ) && entry.as_ref().is_none_or(|p| p["enabled"] == false)
        {
            continue;
        }
        let entry = entry.with_context(|| format!("Terrain pipeline needs {name}"))?;
        ensure!(
            entry["enabled"] == true,
            "Terrain pipeline needs enabled {name}"
        );
        let fragment = entry["graphics"]["fsh"]
            .as_str()
            .context("Missing fragment stage")?;
        let vertex = entry["graphics"]["vsh"]
            .as_str()
            .context("Missing vertex stage")?;
        let stages = entry["stages"].as_array().context("Missing stage plan")?;
        ensure!(
            stages.len() == 2
                && stages
                    .iter()
                    .all(|stage| stage["status"] == "preprocessed-only"),
            "Expected two preprocessed graphics stages for {name}"
        );
        let stage = stages
            .iter()
            .find(|stage| stage["path"] == fragment)
            .context("Missing fragment plan")?;
        let mut attributes: Map<_, _> = ATTRIBUTES
            .iter()
            .enumerate()
            .map(|(location, (name, ty))| {
                (name.to_string(), json!({"type":ty, "location":location}))
            })
            .collect();
        let mut uniforms = Map::new();
        for (u, ty) in [
            ("modelViewMatrix", "mat4"),
            ("projectionMatrix", "mat4"),
            ("normalMatrix", "mat3"),
            ("textureMatrix0", "mat4"),
            ("textureMatrix1", "mat4"),
            ("fixedFogColor", "vec4"),
            ("fogStart", "float"),
            ("fogEnd", "float"),
            ("fogDensity", "float"),
            ("fogScale", "float"),
        ] {
            uniforms.insert(u.into(), json!(ty));
        }
        let gbuffer = name == "gbuffers_terrain";
        let mut reads = BTreeMap::new();
        let mut varyings = Map::new();
        let mut next_varying = 0;
        for source in stages
            .iter()
            .filter_map(|s| s["declarations"].as_array())
            .flatten()
        {
            let mut words = source["source"]
                .as_str()
                .context("Missing stage declaration")?
                .split(|c: char| c.is_whitespace() || matches!(c, ';' | ','))
                .filter(|word| !word.is_empty());
            let qualifier = words.next().unwrap_or_default();
            if !matches!(qualifier, "uniform" | "attribute" | "varying") {
                continue;
            }
            let ty = words.next().context("Missing declaration type")?;
            for ident in words {
                match qualifier {
                    "uniform" if ty.starts_with("sampler") => {
                        let attachment = if let Some(index) = color_slot(ident) {
                            latest[index].as_str()
                        } else {
                            match ident {
                                "tex" | "texture" | "gtexture" => "atlas",
                                "normals" | "specular" | "lightmap" | "noisetex" => ident,
                                "shadow" | "shadowtex0" if ty == "sampler2DShadow" => SHADOW_DEPTH,
                                "shadowtex1" | "watershadow" => SHADOW_RAW,
                                "shadowcolor" | "shadowcolor0" => "shadowcolor0",
                                "shadowcolor1" => "shadowcolor1",
                                "depthtex0" | "gdepthtex" => SCENE_DEPTH,
                                "depthtex1" => OPAQUE_DEPTH,
                                _ => bail!("Terrain pipeline has no resource for {name}.{ident}"),
                            }
                        };
                        reads.insert(ident, attachment.to_owned());
                    }
                    "uniform" => {
                        uniforms.insert(ident.into(), json!(ty));
                    }
                    "attribute" if ident == "mc_Entity" && ty == "vec4" => {
                        attributes.insert(ident.into(), json!({"type":ty, "location":5}));
                    }
                    "attribute" => bail!("Terrain pipeline has no vertex data for {name}.{ident}"),
                    "varying" if !varyings.contains_key(ident) => {
                        varyings.insert(ident.into(), json!({"type":ty, "location":next_varying}));
                        next_varying += match ty {
                            "mat3" => 3,
                            "mat4" => 4,
                            _ => 1,
                        };
                    }
                    _ => {}
                }
            }
        }
        let mut mips: BTreeSet<_> = stage["loader_constants"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|directive| {
                if directive["value"] != true {
                    return None;
                }
                let alias = directive["name"].as_str()?.strip_suffix("MipmapEnabled")?;
                Some(latest[color_slot(alias)?].clone())
            })
            .collect();
        let mut linear = mips.clone();
        if name == "final" {
            if let Some(buffer) = reads.get("gnormal") {
                mips.insert(buffer.clone());
                linear.insert(buffer.clone());
            }
            // SEUS final reconstructs the packed bloom tiles with four bilinear
            // taps. Expose only level zero and filter within it, independently of
            // the mipmap directives for the lighting buffers.
            if let Some(bloom) = reads
                .get("gcolor")
                .filter(|buffer| *buffer == "color0_composite3")
            {
                linear.insert(bloom.clone());
            }
        }
        let writes = match name {
            "shadow" => vec!["shadowcolor0".into(), "shadowcolor1".into()],
            "final" => vec![SURFACE.into()],
            _ => stage["draw_buffers"]["targets"]
                .as_array()
                .context("Missing color routing")?
                .iter()
                .map(|target| {
                    let index = target
                        .as_u64()
                        .filter(|&i| i < 8)
                        .context("Invalid color target")? as usize;
                    let buffer = format!("color{index}_{name}");
                    formats.insert(buffer.clone(), color_formats[index]);
                    if name == "gbuffers_water" && latest[index].ends_with("_gbuffers_terrain") {
                        loaded_outputs.insert(buffer.clone(), latest[index].clone());
                    }
                    latest[index] = buffer.clone();
                    Ok(buffer)
                })
                .collect::<Result<_>>()?,
        };
        let mut pass = json!({
            "name":name, "vertex":vertex, "fragment":fragment, "after":after.into_iter().collect::<Vec<_>>(),
            "reads":reads, "writes":writes, "uniforms":uniforms, "varyings":varyings, "attributes":attributes,
            "clip_space":if name == "final" { "opengl" } else { "opengl_offscreen" },
        });
        if gbuffer || name == "shadow" {
            pass["alpha_cutoff"] = json!(0.1);
        }
        passes.push(pass);
        sampling.push(ColorSampling {
            mipmaps: mips,
            linear,
        });
        after = Some(name);
    }
    let manifest = json!({
        "defines":report["environment"],
        "attachments":formats,
        "external":external,
        "passes":passes,
        "options":options.overrides,
    });
    let mut manifest = manifest;
    if let Some(profile) = &options.profile {
        manifest["profile"] = json!(profile);
    }
    Ok((
        manifest,
        sampling,
        shadow,
        noise_size,
        smoothing,
        loaded_outputs,
    ))
}
