//! WorldPictures: the pictures of the worlds in the list of worlds, read
//! and written on a thread of their own (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use haiku_game::{UiFrame, UiPrim};
use haiku_render::{default_world_picture, PackImage, Renderer};

use crate::picture_news::{PictureNews, PictureStamp};
use crate::picture_work::PictureWork;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pictures of the worlds that the list has shown, and the one that is
/// being taken of the open world.
///
/// The frame loop never waits for a file. It asks for the pictures of the
/// rows in view when the list opens or scrolls, and paints the default one
/// until they are there. The thread does its tasks in their order, so a
/// picture that was given to it before the list opened is in the list.
#[derive(Debug)]
pub struct WorldPictures {
  /// The picture of a world that has none.
  standard: PackImage,
  /// The pictures that were read, with the stamps of their files, by the
  /// folder of the world.
  known: HashMap<String, (PictureStamp, PackImage)>,
  /// The worlds whose files were looked for since the list opened.
  asked: HashSet<String>,
  /// The file for the world that the renderer was told to keep, until the
  /// renderer gives it out.
  due: Option<PathBuf>,
  /// The way to the thread, or None once it has ended.
  work: Option<Sender<PictureWork>>,
  /// What the thread has found.
  news: Receiver<PictureNews>,
  /// The thread, until it is waited for.
  worker: Option<JoinHandle<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WorldPictures {
  /// No pictures yet, and the thread that reads and writes them.
  ///
  /// # Panics
  ///
  /// When the thread cannot start.
  pub fn start() -> WorldPictures {
    let (work, tasks) = mpsc::channel::<PictureWork>();
    let (found, news) = mpsc::channel();
    let worker = thread::Builder::new()
      .name("world pictures".to_string())
      .spawn(move || {
        for task in tasks {
          let news = task.run();
          if news.is_some_and(|news| found.send(news).is_err()) {
            return;
          }
        }
      })
      .expect("the thread of the world pictures starts");
    WorldPictures {
      standard: default_world_picture(),
      known: HashMap::new(),
      asked: HashSet::new(),
      due: None,
      work: Some(work),
      news,
      worker: Some(worker),
    }
  }

  /// The picture of the world in `folder`: its own when it was read, and
  /// the default one until then and when it has none.
  pub fn of(&self, folder: &str) -> &PackImage {
    match self.known.get(folder) {
      Some((_, picture)) => picture,
      None => &self.standard,
    }
  }

  /// Follows the list of worlds in `frame`, that of this frame: looks once
  /// for the picture of each row that comes into view, `file_of` its
  /// folder, and again when the list was closed in between. Returns whether
  /// a picture has changed, so that the frame has to be painted.
  pub fn follow(
    &mut self,
    frame: &UiFrame,
    file_of: impl Fn(&str) -> PathBuf,
  ) -> bool {
    let mut listed = false;
    for prim in &frame.prims {
      let UiPrim::ListRow { folder, .. } = prim else {
        continue;
      };
      listed = true;
      if !self.asked.contains(folder) {
        self.asked.insert(folder.clone());
        self.send(PictureWork::Read {
          folder: folder.clone(),
          file: file_of(folder),
          seen: self.known.get(folder).map(|(stamp, _)| *stamp),
        });
      }
    }
    if !listed {
      self.asked.clear();
    }
    let mut changed = false;
    while let Ok(news) = self.news.try_recv() {
      let before = self.known.remove(&news.folder);
      changed |= before.is_some() || news.picture.is_some();
      if let Some(picture) = news.picture {
        self.known.insert(news.folder, picture);
      }
    }
    changed
  }

  /// Notes that the renderer keeps the world of this frame
  /// (`Renderer::keep_world`) for the picture `file`.
  pub fn expect_world(&mut self, file: PathBuf) {
    self.due = Some(file);
  }

  /// Takes the world that was kept from `renderer`, if it is there by now,
  /// and has the thread make the picture and write it. Without a world to
  /// take it does nothing. With `wait` this thread waits for the GPU, a
  /// frame or two.
  pub fn fetch_world(&mut self, renderer: &mut Renderer, wait: bool) {
    let Some(file) = self.due.take() else {
      return;
    };
    match renderer.take_world_shot(wait) {
      Ok(Some(shot)) => self.send(PictureWork::Write { file, shot }),
      Ok(None) => self.due = Some(file),
      Err(error) => eprintln!(
        "haiku_craft: no picture for {}: {error}",
        file.display()
      ),
    }
  }

  /// Waits until every picture is written, and ends the thread. The list
  /// keeps the pictures that it has.
  pub fn finish(&mut self) {
    self.work = None;
    let ended = self.worker.take().map(JoinHandle::join);
    if let Some(Err(_)) = ended {
      eprintln!("haiku_craft: the thread of the world pictures failed");
    }
  }

  /// Gives `task` to the thread. When the thread has ended, which only a
  /// fault in it can do, that is told once and the list goes on with the
  /// pictures that it has.
  fn send(&mut self, task: PictureWork) {
    let sent = self.work.as_ref().map(|work| work.send(task).is_ok());
    if sent == Some(false) {
      eprintln!("haiku_craft: the thread of the world pictures has ended");
      self.work = None;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_game::{write_world_picture, UiRect};
  use haiku_render::encode_world_picture;
  use std::time::{Duration, Instant};

  /// A frame of the list with a row for each folder of `folders`.
  fn list_of(folders: &[&str]) -> UiFrame {
    let mut frame = UiFrame::new();
    for folder in folders {
      frame.push(UiPrim::ListRow {
        rect: UiRect::new(0, 0, 300, 40),
        picture: UiRect::new(2, 2, 64, 36),
        folder: folder.to_string(),
        lines: Vec::new(),
        selected: false,
      });
    }
    frame
  }

  /// Follows `frame` until a picture changes, for ten seconds at most.
  fn until_news(
    pictures: &mut WorldPictures,
    frame: &UiFrame,
    file_of: impl Fn(&str) -> PathBuf,
  ) {
    let started = Instant::now();
    while !pictures.follow(frame, &file_of) {
      assert!(started.elapsed() < Duration::from_secs(10), "gave up");
      thread::sleep(Duration::from_millis(1));
    }
  }

  #[test]
  fn r606_the_list_shows_the_default_until_a_picture_is_read() {
    let name = format!("haiku_world_pictures_{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a test folder");
    let file_of = |folder: &str| dir.join(format!("{folder}.png"));
    let standard = default_world_picture();
    let bytes = encode_world_picture(&standard).expect("it is encoded");
    write_world_picture(&file_of("old"), &bytes).expect("it is written");
    let mut pictures = WorldPictures::start();
    assert_eq!(pictures.of("old"), &standard);
    let list = list_of(&["new", "old"]);
    until_news(&mut pictures, &list, file_of);
    assert_eq!(pictures.of("old").width(), 256, "the one of the file");
    assert_eq!(pictures.of("new"), &standard, "it has none");
    assert_eq!(pictures.asked.len(), 2, "only what is in view is read");
    assert!(!pictures.follow(&list, file_of), "nothing is new");
    // The list closes and opens, and the picture is gone by then.
    std::fs::remove_file(file_of("old")).expect("the file goes");
    assert!(!pictures.follow(&UiFrame::new(), file_of));
    assert!(pictures.asked.is_empty());
    until_news(&mut pictures, &list, file_of);
    assert_eq!(pictures.of("old"), &standard);
    pictures.finish();
    assert!(!pictures.follow(&list, file_of), "nothing is asked any more");
    std::fs::remove_dir_all(&dir).expect("the test folder goes");
  }
}
