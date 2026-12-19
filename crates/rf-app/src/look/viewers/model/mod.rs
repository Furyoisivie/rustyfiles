//! 3D parts (STL, OBJ): turned with the mouse, zoomed with the wheel (issue 2764, begun from throb's draft in pull request 3131).
//! The file is read and every picture of it drawn off the interface thread.

mod mesh;
mod raster;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::component::v_flex;
use gpui_kit::*;
use rf_win::thumbs::Bgra;

use self::mesh::Mesh;
use self::raster::Camera;
use super::{image::render_image_owned, zoom::zoom_offset};
use crate::look::viewer::{Prepared, Probe, ThemeChoice, Viewer, looks_like_text};
use crate::t;

/// The whole file is in memory while it is read.
const MAX_FILE: u64 = 512 << 20;

#[derive(Default)]
pub struct ModelViewer {
    view: Option<Entity<ModelView>>,
}

impl Viewer for ModelViewer {
    fn name(&self) -> &'static str {
        "model"
    }
    fn priority(&self) -> i32 {
        0
    }
    fn can_handle(&self, f: &Probe) -> bool {
        // (a compiler's .obj is not a model: it stays with the hex view. A file still being downloaded has no path to read.)
        f.is_file() && (f.ext == "stl" || f.ext == "obj" && looks_like_text(&f.head)) && crate::look::stream::parse(&f.path).is_none()
    }
    fn prepare(&mut self, f: &Probe, cx: &mut App) -> Prepared {
        let (path, ext) = (f.path.clone(), f.ext.clone());
        self.view = Some(cx.new(|cx| {
            let work = cx.background_spawn(async move { read(&path, &ext) });
            let load = cx.spawn(async move |this: WeakEntity<ModelView>, cx| {
                let result = work.await;
                let _ = this.update(cx, |v, cx| {
                    crate::look::trace::mark("3D model read");
                    match result {
                        Ok(mesh) => v.mesh = Some(Arc::new(mesh)),
                        Err(e) => v.error = Some(e.to_string()),
                    }
                    cx.notify();
                });
            });
            cx.on_release(|v: &mut ModelView, cx| {
                v.closed.store(true, Ordering::Relaxed);
                if let Some(image) = v.image.take() {
                    cx.drop_image(image, None);
                }
            })
            .detach();
            ModelView { mesh: None, error: None, camera: Camera::default(), drag: None, image: None, drawn: None, busy: false, closed: Default::default(), _load: load }
        }));
        let mut p = Prepared::new((900.0, 660.0), super::file_name(&f.path));
        p.overlay_titlebar = true;
        p.drag_by_body = false;
        p.theme = Some(ThemeChoice::Dark);
        p
    }
    fn render(&mut self, _window: &mut Window, _cx: &mut App) -> AnyElement {
        self.view.as_ref().map_or_else(|| div().into_any_element(), |v| v.clone().into_any_element())
    }
    fn cleanup(&mut self) {
        self.view = None;
    }
}

fn read(path: &Path, ext: &str) -> anyhow::Result<Mesh> {
    let size = std::fs::metadata(path)?.len();
    anyhow::ensure!(size <= MAX_FILE, "{} MB", size >> 20);
    Mesh::read(ext, std::fs::read(path)?)
}

/// What a picture was drawn for.
type Shot = (Camera, (usize, usize));

struct ModelView {
    mesh: Option<Arc<Mesh>>,
    error: Option<String>,
    camera: Camera,
    drag: Option<Point<Pixels>>,
    image: Option<Arc<RenderImage>>,
    drawn: Option<Shot>,
    busy: bool,
    closed: Arc<AtomicBool>,
    _load: Task<()>,
}

impl ModelView {
    /// One picture at a time: what the mouse did meanwhile is all in the next one.
    fn draw(&mut self, shot: Shot, cx: &mut Context<Self>) {
        let Some(mesh) = self.mesh.clone().filter(|_| !self.busy && self.drawn != Some(shot)) else { return };
        self.busy = true;
        let closed = self.closed.clone();
        let work = cx.background_spawn(async move {
            let (camera, (w, h)) = shot;
            render_image_owned(Bgra { width: w as u32, height: h as u32, data: raster::draw(&mesh, camera, (w, h), &closed)? })
        });
        cx.spawn(async move |this, cx| {
            let image = work.await;
            let _ = this.update(cx, |v, cx| {
                crate::look::trace::mark("3D model drawn");
                if let Some(old) = std::mem::replace(&mut v.image, image) {
                    cx.drop_image(old, None);
                }
                (v.busy, v.drawn) = (false, Some(shot));
                cx.notify();
            });
        })
        .detach();
    }
}

/// A length in four digits: 1250, 85.36, 0.01234.
fn short(v: f32) -> String {
    let decimals = (3 - v.max(1e-6).log10().floor() as i32).clamp(0, 9) as usize;
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').into() } else { s }
}

impl Render for ModelView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = window.viewport_size();
        let pixels = |v: Pixels| (f32::from(v) * window.scale_factor()).round().clamp(1.0, 8192.0) as usize;
        self.draw((self.camera, (pixels(view.width), pixels(view.height))), cx);
        let side = f32::from(view.width.min(view.height)).max(1.0);

        let press = cx.listener(|v, ev: &MouseDownEvent, _, cx| {
            if ev.button == MouseButton::Left && ev.click_count == 2 {
                v.camera = Camera::default();
                cx.notify();
            }
            v.drag = Some(ev.position);
        });
        let press = std::rc::Rc::new(press);
        let mut root = div().id("look-model").relative().size_full().overflow_hidden().bg(rgb(0x1c1c1c)).text_color(rgb(0xf0f0f0));
        for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            let press = press.clone();
            root = root.on_mouse_down(button, move |ev, window, cx| press(ev, window, cx));
        }
        root = root
            .on_mouse_move(cx.listener(move |v, ev: &MouseMoveEvent, _, cx| {
                let Some(from) = v.drag else { return };
                let Some(button) = ev.pressed_button else {
                    v.drag = None;
                    return;
                };
                let (dx, dy) = (f32::from(ev.position.x - from.x) / side, f32::from(ev.position.y - from.y) / side);
                if button == MouseButton::Left {
                    // a drag across the view is a bit more than half a turn; from below to above, never head over heels
                    v.camera.yaw += dx * 4.0;
                    v.camera.pitch = (v.camera.pitch + dy * 4.0).clamp(-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2);
                } else {
                    v.camera.pan = (v.camera.pan.0 + dx, v.camera.pan.1 + dy);
                }
                v.drag = Some(ev.position);
                cx.notify();
            }))
            .on_scroll(cx.listener(move |v, ev: &ScrollEvent, _, cx| {
                let notches = match ev.delta {
                    ScrollDelta::Pixels(p) => f32::from(p.y) / 100.0,
                    ScrollDelta::Lines(l) => l.y / 3.0,
                };
                let new = (v.camera.zoom * 1.2f32.powf(notches)).clamp(0.2, 100.0);
                // what is under the pointer stays there
                let pointer = (f32::from(ev.position.x - view.width / 2.0) / side, f32::from(ev.position.y - view.height / 2.0) / side);
                v.camera.pan = zoom_offset(v.camera.pan, pointer, v.camera.zoom, new);
                v.camera.zoom = new;
                cx.notify();
            }));

        let middle = || v_flex().absolute().inset_0().items_center().justify_center().gap_2();
        if let Some(e) = &self.error {
            return root.child(middle().child(t!("Bu model açılamadı")).child(div().text_xs().opacity(0.7).child(e.clone())));
        }
        let (Some(mesh), Some(image)) = (&self.mesh, &self.image) else {
            return root.child(middle().opacity(0.6).child(t!("Yükleniyor…")));
        };
        let size = mesh.size.map(short).join(" × ");
        root.child(img(image.clone()).absolute().inset_0().size_full().object_fit(ObjectFit::Fill)).child(
            v_flex()
                .absolute()
                .left(px(8.))
                .bottom(px(8.))
                .px_2()
                .py_1()
                .rounded(px(6.))
                .bg(hsla(0., 0., 0., 0.5))
                .text_xs()
                .child(format!("{size}  ·  {} {}", mesh.triangles.len(), t!("üçgen")))
                .child(div().opacity(0.6).child(t!("Döndürmek için sürükleyin • Yakınlaştırmak için kaydırın • Taşımak için sağ tuşla sürükleyin"))),
        )
    }
}
