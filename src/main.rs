// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Arc;
use std::time::Instant;
use cosmic::dialog::file_chooser;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use url::Url;
use uuid::Uuid;
use app::Jams;
use crate::app::ContextPage;

/// The `app` module is used by convention to indicate the main component of our application.
mod app;
mod core;
mod icon_cache;

pub const BLANK_ALBUM_DARK: &[u8] =
    include_bytes!(".././res/graphics/album-dark-mode.png");

pub const BLANK_ALBUM_LIGHT: &[u8] =
    include_bytes!(".././res/graphics/album-light-mode.png");


// TODO implement this in app logic. stub for mpris functionality.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum RepeatState {
    #[default]
    Disabled,
    Track,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MprisMeta {
    url_opt: Option<url::Url>,
    album: String,
    album_art_opt: Option<url::Url>,
    album_artist: String,
    album_year_opt: Option<i32>,
    artists: Vec<String>,
    title: String,
    disc_number: i32,
    track_number: i32,
    duration_micros: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MprisState {
    position_micros: i64,
    paused: bool,
    volume: f64,
    repeat_state: RepeatState,
    fullscreen: bool
}

#[derive(Clone, Debug)]
pub enum MprisEvent {
    Meta(Box<MprisMeta>),
    State(MprisState),
}

/// This is the enum that contains all the possible variants that your application will need to transmit messages.
/// This is used to communicate between the different parts of your application.
/// If your application does not need to send messages, you can use an empty enum or `()`.
#[derive(Debug, Clone)]
pub enum Message {
    LaunchUrl(String),
    ToggleContextPage(ContextPage),
    Cancelled,
    CloseError,
    Error(String),
    FileRead(Url, String),
    OpenError(Arc<file_chooser::Error>),
    AddFolder,
    AddSongsToLibrary(Url),
    StartPlayingNewTrack(Uuid),
    PauseCurrentTrack,
    ResumeCurrentTrack,
    WatchTick(Instant),
    Scrub(u8),
    SkipNext,
    SkipPrev,
    SearchExpand,
    SearchInput(String),
    DebugStub,
    SearchMinimize,
    SaveLibraryLocation,
    ResetLibraryLocation,
    ReOpenLibraryLocation,
    PlayPause,
    SelectAlbum(Uuid),
    SelectArtist(Uuid),
    MprisChannel(
        Box<MprisMeta>,
        MprisState,
        mpsc::UnboundedSender<MprisEvent>,
    ),
}

/// The `cosmic::app::run()` function is the starting point of your application.
/// It takes two arguments:
/// - `settings` is a structure that contains everything relevant with your app's configuration, such as antialiasing, themes, icons, etc...
/// - `()` is the flags that your app needs to use before it starts.
///  If your app does not need any flags, you can pass in `()`.
fn main() -> cosmic::iced::Result {
    // For any error, return an exit code -1. Otherwise, return the exit code provided.
    let settings = cosmic::app::Settings::default();
    cosmic::app::run::<Jams>(settings, ())
}