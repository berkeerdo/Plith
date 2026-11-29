//! The review set of one theme world (`--world <id> <new folder>`, `all` for firn, kablo, serit
//! and halka in one folder), at 1x and 2x: the collapsed pill looks Karot, Clock, Playing and
//! Hidden; the audio (also a tall mixer and the outputs list), media and welcome pages open; the
//! expand strip; and the settings Look section with every theme card.
//!
//! The pages are built as the app builds them: the pack's `floor.reserve_bottom` goes through
//! `audio_page_reserved` and `reserve::clear`, as `Inputs.reserve_bottom` does.
//!
//! The strip is one PNG per morph progress (0, 0.25, 0.40, 0.55, 0.70, 1.0) of a BRISK expand
//! from the Karot pill to the welcome page, stepped at 240 Hz the way the render loop steps it:
//! each frame is the first one whose progress reaches the target, with the island shape, the
//! material layers and the content opacity that frame has (the page content waits until the
//! signature's content gate opens, as the loop's gate does).

use super::{
    BOTTOM, CELL_W, Canvas, EDGE, PILL_GAP, SCALE_CELL, idle_states, png, px, sheet_facts,
};
use plith_core::draw::{ArtId, ArtPixels, DisplayList, PageContent};
use plith_core::geometry::IslandShape;
use plith_core::island::IslandMotion;
use plith_core::lang::Lang;
use plith_core::material::art::{MaterialArt, ThemePaint};
use plith_core::material::{MaterialLayers, MaterialMotion, morph_progress};
use plith_core::page::{PageLayer, PageLayers};
use plith_core::pages::audio::{PickMode, audio_page_reserved, audio_view};
use plith_core::pages::fixtures;
use plith_core::pages::idle_pill::{idle_pill, rest_shape};
use plith_core::pages::media::media_page;
use plith_core::pages::reserve::clear;
use plith_core::pages::welcome::welcome_page;
use plith_core::pages::{PageBuild, PageId};
use plith_core::settings::IdleLook;
use plith_core::shapes::REST;
use plith_core::sheet::{ICON_ART, ICON_DIP, Section, SheetView, sheet_build};
use plith_core::spring::Spring;
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::hex;
use plith_core::theme::pack::{Pack, Signature, parse_pack};
use plith_core::theme::registry::{Picks, Registry, ThemeId};
use plith_core::tuning::BRISK;
use plith_render::offscreen::Offscreen;
use plith_render::paint::PaintFrame;
use plith_render::{TextSystem, render_sheet_offscreen};
use std::path::Path;
use std::sync::Arc;

#[path = "../render_sheet/cards.rs"]
mod cards;

type Error = Box<dyn std::error::Error>;

/// The language of the set.
const LANG: Lang = Lang::Tr;
/// The morph progress of each strip frame.
const STRIP_AT: [f64; 6] = [0.0, 0.25, 0.40, 0.55, 0.70, 1.0];
/// A frame this far under a target still counts as reaching it.
const PROGRESS_EPS: f64 = 0.003;
/// One frame at 240 Hz, in seconds.
const FRAME_S: f64 = 1.0 / 240.0;
/// The strip search gives up here, in ms since the expand.
const STRIP_LIMIT_MS: f64 = 2000.0;
/// The worlds of `all`, the control last.
const WORLDS: [&str; 4] = ["firn", "kablo", "serit", "halka"];

/// One island: its shape, what it shows and how far the material has moved.
struct Shot {
    shape: IslandShape,
    content: Arc<PageContent>,
    pages: Vec<PageLayer>,
    opacity: f32,
    layers: MaterialLayers,
}

/// A world: its pack, the paint at one scale and the strip height its pages keep clear.
struct World {
    id: ThemeId,
    pack: &'static BuiltinPack,
    parsed: Pack,
}

impl World {
    fn new(name: &str) -> Result<Self, Error> {
        let (pack, parsed) = BUILTIN
            .iter()
            .filter_map(|b| Some((b, parse_pack(b.manifest).ok()?)))
            .find(|(_, p)| p.id == name)
            .ok_or_else(|| format!("{name} is not a built-in theme"))?;
        let id = ThemeId::parse(name).ok_or("bad theme id")?;
        Ok(Self { id, pack, parsed })
    }

    fn signature(&self) -> Signature {
        self.parsed.signature
    }

    fn reserve(&self) -> f64 {
        self.parsed.placement.reserve_bottom
    }

    fn picks() -> Picks<'static> {
        Picks {
            accent: None,
            floor: None,
            windows_accent: None,
        }
    }

    /// The paint as the app sends it at `scale`: the 2x files from 1.5 on, the edge strip when
    /// the pack has one and every overlay in `motion.overlays` order.
    fn paint(&self, scale: f64) -> Result<ThemePaint, Error> {
        let (suffix, scale_class) = if scale >= 1.5 { ("2x", 2) } else { ("1x", 1) };
        let get = |base: &str| decode(self.pack, &format!("{base}-{suffix}"));
        let edge = match self.parsed.placement.edge_height {
            Some(_) => Some(get("edge")?),
            None => None,
        };
        let overlays = self.parsed.overlays.iter().map(|n| get(n));
        let art = MaterialArt {
            floor: get("floor")?,
            edge,
            overlays: overlays.collect::<Result<_, _>>()?,
            scale_class,
        };
        let resolved = Registry::builtin().resolve(&self.id, Self::picks());
        let (open, collapsed) = (resolved.open, resolved.collapsed);
        ThemePaint::material(
            self.id.clone(),
            open,
            collapsed,
            Arc::new(art),
            &self.parsed,
        )
        .map_err(Error::from)
    }
}

fn decode(pack: &BuiltinPack, name: &str) -> Result<Arc<ArtPixels>, Error> {
    let bytes = pack
        .files
        .iter()
        .find(|(file, _)| *file == name)
        .ok_or_else(|| format!("no file {name}"))?
        .1;
    let art = plith_media::art::decode_image(bytes, u32::MAX)
        .ok_or_else(|| format!("{name} does not decode"))?;
    Ok(Arc::new(ArtPixels {
        id: ArtId(art.id),
        width: art.width,
        height: art.height,
        bgra: art.bgra,
    }))
}

fn page_shot(id: PageId, build: &PageBuild, sig: Signature) -> Shot {
    let mut content = PageContent::empty();
    content.art = vec![Arc::new(fixtures::art())];
    content.pages[id.index()] = Arc::new(build.list.clone());
    Shot {
        shape: build.shape,
        content: Arc::new(content),
        pages: vec![PageLayer {
            page: id.index(),
            offset: 0.0,
            opacity: 1.0,
        }],
        opacity: 1.0,
        layers: MaterialLayers::open(sig),
    }
}

fn pill_shot(list: DisplayList, shape: IslandShape, sig: Signature) -> Shot {
    let mut content = PageContent::empty();
    content.pill = Arc::new(list);
    Shot {
        shape,
        content: Arc::new(content),
        pages: Vec::new(),
        opacity: 0.0,
        layers: MaterialLayers::collapsed(sig),
    }
}

/// Paints one shot at its own size; returns the rows and the pixel size.
fn paint_shot(shot: &Shot, paint: &ThemePaint) -> Result<(Vec<u8>, usize, usize), Error> {
    let frame = PaintFrame {
        shape: shot.shape,
        origin: (0.0, 0.0),
        pages: PageLayers::of(&shot.pages),
        content_opacity: shot.opacity,
        content: Arc::clone(&shot.content),
        content_gen: 1,
        live: fixtures::live_values(),
        material: shot.layers,
    };
    let (w, h) = (px(shot.shape.width), px(shot.shape.height));
    let (w32, h32) = (u32::try_from(w)?, u32::try_from(h)?);
    let mut target = Offscreen::new(w32, h32, super::scale(), paint.open(), TextSystem::new()?)?;
    target.set_theme(paint.clone());
    Ok((target.render(&frame)?, w, h))
}

/// The shot centred, flush under the screen edge on the desk.
fn row(shot: &Shot, paint: &ThemePaint) -> Result<Canvas, Error> {
    let width = CELL_W.max(shot.shape.width + 2.0 * PILL_GAP);
    let mut canvas = Canvas::desk(
        width,
        EDGE + shot.shape.height + BOTTOM,
        hex(0x1B, 0x1D, 0x21),
    );
    let (rows, w, h) = paint_shot(shot, paint)?;
    canvas.over(&rows, w, h, px((width - shot.shape.width) / 2.0), px(EDGE));
    Ok(canvas)
}

fn collapsed(look: IdleLook, sig: Signature) -> Shot {
    let facts = idle_states::idle_facts(LANG);
    pill_shot(idle_pill(look, &facts), rest_shape(look), sig)
}

/// The collapsed and open states of `world`, by file name. The pages keep its reserve clear.
fn states(world: &World) -> Vec<(&'static str, Shot)> {
    let (sig, reserve) = (world.signature(), world.reserve());
    let audio = |facts| {
        let view = audio_view(&fixtures::lit(facts), PickMode::None, LANG);
        let page = audio_page_reserved(&view, fixtures::CLOCK, LANG, reserve);
        page_shot(PageId::Audio, &clear(page, reserve), sig)
    };
    let media = media_page(&fixtures::media_playing(), fixtures::CLOCK, LANG);
    let welcome = welcome_page(&idle_states::rest(LANG), None);
    vec![
        ("pill-karot", collapsed(IdleLook::Karot, sig)),
        ("pill-clock", collapsed(IdleLook::Clock, sig)),
        ("pill-playing", collapsed(IdleLook::Playing, sig)),
        ("pill-hidden", collapsed(IdleLook::Hidden, sig)),
        ("open-audio", audio(&fixtures::banana())),
        ("open-audio-tall", audio(&fixtures::potato())),
        (
            "open-audio-outputs",
            audio(&fixtures::no_voicemeeter_many()),
        ),
        (
            "open-media",
            page_shot(PageId::Media, &clear(media, reserve), sig),
        ),
        (
            "open-welcome",
            page_shot(PageId::Welcome, &clear(welcome, reserve), sig),
        ),
    ]
}

/// What the strip steps: the island, the page content opacity and the material timeline.
struct Expand {
    island: IslandMotion,
    opacity: Spring,
    material: MaterialMotion,
    t_ms: f64,
}

impl Expand {
    /// The next frame's state; the content spring is held at 0 until the content gate opens.
    fn advance(&mut self, rest: f64, open: f64) -> f64 {
        let progress = morph_progress(self.island.shape().height, rest, open);
        self.material.advance(self.t_ms, progress);
        if self.material.content_gate() && self.opacity.target() < 0.5 {
            self.opacity.retarget(1.0, BRISK.opacity);
        }
        progress
    }

    fn step(&mut self) {
        self.island.step(FRAME_S);
        self.opacity.step(FRAME_S);
        self.t_ms += FRAME_S * 1000.0;
    }

    /// This frame as a shot of the welcome page over the Karot pill.
    fn shot(&self, page: &Shot, pill: &Arc<DisplayList>, progress: f64) -> Shot {
        let mut content = (*page.content).clone();
        content.pill = Arc::clone(pill);
        let layers = self.material.layers(self.t_ms, progress);
        #[allow(clippy::cast_possible_truncation)]
        // An opacity in 0..=1.
        let value = self.opacity.value().clamp(0.0, 1.0) as f32;
        Shot {
            shape: self.island.shape(),
            content: Arc::new(content),
            pages: page.pages.clone(),
            opacity: if self.material.masks_content(&layers) {
                0.0
            } else {
                value
            },
            layers,
        }
    }
}

/// The strip: a BRISK expand from the Karot pill to the welcome page, one shot per `STRIP_AT`
/// target with its morph progress and time. A target the morph never reaches gets the last frame.
fn strip(world: &World) -> Vec<(f64, f64, Shot)> {
    let welcome = welcome_page(&idle_states::rest(LANG), None);
    let welcome = clear(welcome, world.reserve());
    let page = page_shot(PageId::Welcome, &welcome, world.signature());
    let pill = Arc::new(idle_pill(IdleLook::Karot, &idle_states::idle_facts(LANG)));
    let mut island = IslandMotion::new(rest_shape(IdleLook::Karot), BRISK);
    island.retarget(welcome.shape);
    let mut material = MaterialMotion::new(world.signature());
    material.expand(0.0, 0.0);
    let opacity = Spring::new(0.0, BRISK.opacity).with_eps(0.002, 0.01);
    let mut run = Expand {
        island,
        opacity,
        material,
        t_ms: 0.0,
    };
    let mut out = Vec::new();
    let mut progress = 0.0;
    while out.len() < STRIP_AT.len() && run.t_ms < STRIP_LIMIT_MS {
        progress = run.advance(REST.height, welcome.shape.height);
        if progress + PROGRESS_EPS >= STRIP_AT[out.len()] {
            out.push((progress, run.t_ms, run.shot(&page, &pill, progress)));
            continue;
        }
        run.step();
    }
    while out.len() < STRIP_AT.len() {
        out.push((progress, run.t_ms, run.shot(&page, &pill, progress)));
    }
    out
}

/// Decodes the About icon tile at `side` pixels, as `render_sheet` does.
fn load_icon(side: u32) -> Result<Arc<ArtPixels>, Error> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../plith/assets/plith-tile-256.png");
    let (width, height, pixels) = png::decode_png(&path, Some(side))?;
    Ok(Arc::new(ArtPixels {
        id: ICON_ART,
        width,
        height,
        bgra: Arc::from(pixels),
    }))
}

/// The settings window's Look section with `world` picked and every theme card, in the world's
/// sheet palette.
fn render_settings(dir: &Path, world: &World, factor: f64) -> Result<(), Error> {
    let palette = Registry::builtin().resolve(&world.id, World::picks()).sheet;
    let mut facts = sheet_facts::sheet_facts(LANG);
    facts.previews = sheet_facts::previews(&sheet_facts::idle_facts(LANG), false);
    facts.settings.theme = world.id.clone();
    facts.set_colour(&Registry::builtin(), None);
    let view = SheetView {
        section: Section::Look,
        ..SheetView::default()
    };
    let (list, _) = sheet_build(&facts, &view);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // The icon is a few dozen pixels.
    let icon_px = (ICON_DIP * factor).round().min(256.0) as u32;
    let mut art = vec![load_icon(icon_px)?];
    art.extend(cards::card_arts(factor));
    let rows = render_sheet_offscreen(&list, factor, palette, &art)?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // The sheet is 760 by 560 DIP.
    let size = |dip: f64| (dip * factor).ceil() as u32;
    let file = dir.join(format!("{}-settings-look-{factor}x.png", world.id.as_str()));
    png::write_png(&file, &rows, size(760.0), size(560.0))?;
    Ok(())
}

/// Writes the set of `world` at one `factor` into `dir`.
fn render_world(dir: &Path, world: &World, factor: f64) -> Result<(), Error> {
    SCALE_CELL.with(|s| s.set(factor));
    let name = world.id.as_str();
    let paint = world.paint(factor)?;
    for (state, shot) in states(world) {
        let file = dir.join(format!("{name}-{state}-{factor}x.png"));
        super::write_png(&file, &row(&shot, &paint)?)?;
    }
    for (progress, t_ms, shot) in strip(world) {
        let tag = format!("{:03.0}", progress * 100.0);
        let file = dir.join(format!("{name}-strip-p{tag}-{factor}x.png"));
        println!(
            "{name} strip {factor}x progress {progress:.2} at {t_ms:.1} ms: {:.1}x{:.1}, \
             content {:.2}, reveal {:.2}, pill {:.2}",
            shot.shape.width,
            shot.shape.height,
            shot.opacity,
            shot.layers.reveal.fraction(),
            shot.layers.pill
        );
        super::write_png(&file, &row(&shot, &paint)?)?;
    }
    render_settings(dir, world, factor)
}

/// Reads the arguments of `--world <id> <folder>` (or `--halka <folder>`, id `halka`) after `flag`.
pub(super) fn parse(
    flag: &str,
    it: &mut impl Iterator<Item = std::ffi::OsString>,
) -> Result<Option<(String, std::path::PathBuf)>, String> {
    let id = if flag == "--halka" {
        "halka".to_owned()
    } else {
        let id = it.next().ok_or("--world needs an id")?;
        id.to_string_lossy().into_owned()
    };
    let dir = it.next().ok_or(format!("{flag} needs a folder"))?;
    Ok(Some((id, dir.into())))
}

/// Writes the whole set of `which` (a world id or `all`) at 1x and 2x into the new folder `dir`.
pub(super) fn render(which: &str, dir: &Path) -> Result<(), Error> {
    let names: Vec<&str> = if which == "all" {
        WORLDS.to_vec()
    } else {
        vec![which]
    };
    let worlds = names
        .into_iter()
        .map(World::new)
        .collect::<Result<Vec<_>, _>>()?;
    let dir = super::out_dir(Some(dir))?;
    for world in &worlds {
        for factor in [1.0, 2.0] {
            render_world(&dir, world, factor)?;
        }
    }
    println!("{}", dir.display());
    Ok(())
}
