use eframe::egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

const MAX_CACHED: usize = 600;
const MAX_SIZE: u32 = 400;

type Loaded = (PathBuf, Option<ColorImage>);

/// Chargement asynchrone de miniatures redimensionnées, avec cache borné.
pub struct Thumbnails {
    cache: HashMap<PathBuf, Option<TextureHandle>>,
    pending: HashSet<PathBuf>,
    requests: Sender<PathBuf>,
    results: Receiver<Loaded>,
}

impl Thumbnails {
    pub fn new(ctx: &Context) -> Self {
        let (req_tx, req_rx) = channel::<PathBuf>();
        let (res_tx, res_rx) = channel::<Loaded>();
        let req_rx = Arc::new(Mutex::new(req_rx));
        for _ in 0..3 {
            let req_rx = req_rx.clone();
            let res_tx = res_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                loop {
                    let Ok(path) = req_rx.lock().unwrap().recv() else {
                        break;
                    };
                    let image = image::open(&path).ok().map(|img| {
                        let img = if img.width() > MAX_SIZE || img.height() > MAX_SIZE {
                            img.thumbnail(MAX_SIZE, MAX_SIZE)
                        } else {
                            img
                        };
                        let rgba = img.to_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
                    });
                    if res_tx.send((path, image)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
        Self {
            cache: HashMap::new(),
            pending: HashSet::new(),
            requests: req_tx,
            results: res_rx,
        }
    }

    pub fn clear(&mut self) {
        self.cache.clear();
        self.pending.clear();
    }

    pub fn poll(&mut self, ctx: &Context) {
        if self.cache.len() > MAX_CACHED {
            self.cache.clear();
        }
        while let Ok((path, image)) = self.results.try_recv() {
            self.pending.remove(&path);
            let texture = image.map(|img| {
                ctx.load_texture(path.display().to_string(), img, TextureOptions::LINEAR)
            });
            self.cache.insert(path, texture);
        }
    }

    /// Retourne la texture et sa taille en pixels si elle est prête, sinon la demande.
    pub fn get(&mut self, path: &Path) -> Option<(TextureId, Vec2)> {
        match self.cache.get(path) {
            Some(texture) => texture.as_ref().map(|t| (t.id(), t.size_vec2())),
            None => {
                if self.pending.insert(path.to_path_buf()) {
                    let _ = self.requests.send(path.to_path_buf());
                }
                None
            }
        }
    }
}
