//! The session screen: a timeline of clips that everyone in the session
//! edits together, with the engine's transport on top.
//!
//! It runs the same in a browser and in a desktop app. What differs between
//! them (a clock, a frame timer, a connection) comes in as a [`Platform`].
//!
//! Each kind of state is kept where it belongs:
//!
//! - **Document** (the clips): in the [`Session`]'s shared timeline, changed
//!   only by actions. An action applies here at once and is sent to the rest.
//! - **Presence** (cursors, selections, drags in progress): in the session,
//!   sent as it changes, never saved.
//! - **Room** (the transport): mirrored from the engine.
//! - **View** (what this window is dragging): a local signal.

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use dioxus::prelude::*;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender};
use futures_util::StreamExt;
use session::{Frame, Presence, Session};
use timeline::{Clip, ClipId, TRACKS, TimelineAction};
use transport::{Micros, TransportAction, TransportState, Update};

const WIDTH: f64 = 800.0;
const ROW: f64 = 44.0;
const BEATS_PER_BAR: f64 = 4.0;
const NEW_CLIP_BEATS: f64 = 4.0;
/// How often we repeat our presence and say what we have (about two seconds).
const HEARTBEAT_FRAMES: u32 = 120;

/// What the screen needs from wherever it's running.
#[derive(Clone)]
pub struct Platform {
    /// Different for every participant.
    pub peer: u64,
    pub name: String,
    /// Frames out, to everyone else.
    pub send: UnboundedSender<Vec<u8>>,
    /// Frames in. The screen takes it once.
    pub incoming: Rc<RefCell<Option<UnboundedReceiver<Vec<u8>>>>>,
    /// This machine's clock, in microseconds.
    pub now_micros: fn() -> f64,
    /// Resolves at the next screen refresh.
    pub next_frame: fn() -> Pin<Box<dyn Future<Output = ()>>>,
}

/// The engine's transport as we know it, and how far its clock is ahead of ours.
#[derive(Clone, Copy, PartialEq)]
struct Mirror {
    state: TransportState,
    clock_offset: f64,
}

/// View state: the clip this window is dragging, and where in the clip it was grabbed.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    clip: ClipId,
    grab_beats: f64,
}

#[component]
pub fn App() -> Element {
    let platform: Platform = use_context();
    let (now, next_frame) = (platform.now_micros, platform.next_frame);
    let out = use_hook(|| CopyValue::new(platform.send.clone()));
    let send = move |frame: Frame| {
        let _ = out.read().unbounded_send(frame.encode());
    };

    let mut session = use_signal(|| Session::new(platform.peer, platform.name.clone()));
    let mut mirror = use_signal(|| None::<Mirror>);
    let mut refused = use_signal(|| None::<String>);
    let mut drag = use_signal(|| None::<Drag>);
    let mut made = use_signal(|| 0u64);
    let mut heartbeat = use_signal(|| 0u32);

    // Frames in. Everything that arrived since we last looked is taken as one batch.
    let incoming = platform.incoming.clone();
    use_future(move || {
        let incoming = incoming.clone();
        async move {
            let Some(mut incoming) = incoming.borrow_mut().take() else { return };
            while let Some(first) = incoming.next().await {
                let mut arrived = vec![first];
                while let Ok(more) = incoming.try_recv() {
                    arrived.push(more);
                }
                let frames: Vec<Frame> = arrived.iter().filter_map(|bytes| Frame::decode(bytes)).collect();
                for frame in &frames {
                    match frame {
                        Frame::Transport(Update { state, now: engine_now }) => {
                            mirror.set(Some(Mirror { state: *state, clock_offset: *engine_now as f64 - now() }));
                        }
                        Frame::Refused(why) => refused.set(Some(why.clone())),
                        _ => {}
                    }
                }
                let replies = session.write().receive(frames);
                replies.into_iter().for_each(send);
            }
        }
    });

    // Now and then: repeat our presence (so newcomers see us), and say what
    // we have (so anything that went missing is sent again).
    use_future(move || async move {
        loop {
            let hello = session.write().presence_frame();
            send(hello);
            send(session.read().version());
            heartbeat += 1; // also re-renders, so people who left disappear
            for _ in 0..HEARTBEAT_FRAMES {
                next_frame().await;
            }
        }
    });

    let _ = heartbeat();
    let length = mirror().map_or(64.0, |m| m.state.length_beats);
    let clips = session.read().timeline().clips().to_vec();
    let me = session.read().me().clone();
    let others = session.read().others();

    // Where the pointer is, in tracks and beats. Nothing inside the tracks
    // takes pointer events, so coordinates are always the tracks' own.
    let at = move |e: &MouseEvent| {
        let point = e.element_coordinates();
        (((point.y / ROW).max(0.0) as u32).min(TRACKS - 1), (point.x / WIDTH * length).clamp(0.0, length))
    };
    let clip_at = move |track: u32, beats: f64| {
        let timeline = session.read().timeline();
        timeline.clips().iter().rev().find(|c| c.track == track && beats >= c.start_beats && beats < c.start_beats + c.length_beats).copied()
    };
    let mut present = move |change: &dyn Fn(&mut Presence)| {
        let frame = session.write().update_presence(change);
        frame.into_iter().for_each(send);
    };
    let mut run = move |action: TimelineAction| match session.write().execute(action) {
        Ok(frame) => send(frame),
        Err(why) => refused.set(Some(why.to_string())),
    };

    let remove_selected = move |_| {
        if let Some(id) = session.read().me().selected {
            run(TimelineAction::RemoveClip { id });
            present(&|p| p.selected = None);
        }
    };
    let undo = move |_| {
        let frame = session.write().undo();
        frame.into_iter().for_each(send);
    };

    rsx! {
        style { {CSS} }
        main {
            header {
                h1 { "daw-lite" }
                span { class: "people",
                    span { class: "person", style: "background: hsl({me.hue} 70% 45%)", "{me.name} (you)" }
                    for (peer, person) in others.iter() {
                        span { key: "{peer}", class: "person", style: "background: hsl({person.hue} 70% 45%)", "{person.name}" }
                    }
                }
            }

            div { class: "stage",
                Ruler { length, on_seek: move |beats| send(Frame::Action(TransportAction::Seek { beats })) }
                div {
                    class: "tracks",
                    style: "height: {ROW * f64::from(TRACKS)}px",
                    onmousemove: move |e| {
                        let (track, beats) = at(&e);
                        let dragging = drag().map(|d| (d.clip, track, (beats - d.grab_beats).round().clamp(0.0, length - 1.0)));
                        present(&|p| {
                            p.cursor = Some((track, (beats * 4.0).round() / 4.0));
                            if dragging.is_some() {
                                p.dragging = dragging;
                            }
                        });
                    },
                    onmousedown: move |e| {
                        let (track, beats) = at(&e);
                        let hit = clip_at(track, beats);
                        drag.set(hit.map(|c| Drag { clip: c.id, grab_beats: beats - c.start_beats }));
                        present(&|p| {
                            p.selected = hit.map(|c| c.id);
                            p.dragging = hit.map(|c| (c.id, c.track, c.start_beats));
                        });
                    },
                    // The drop: one change to the document, however long the drag was.
                    onmouseup: move |_| {
                        let dropped = session.read().me().dragging;
                        if let (Some(_), Some((id, track, start_beats))) = (drag.take(), dropped) {
                            if clip_at(track, start_beats).is_none_or(|c| c.id != id || c.start_beats != start_beats) {
                                run(TimelineAction::MoveClip { id, track, start_beats });
                            }
                        }
                        present(&|p| p.dragging = None);
                    },
                    onmouseleave: move |_| {
                        drag.set(None);
                        present(&|p| (p.cursor, p.dragging) = (None, None));
                    },
                    ondoubleclick: move |e| {
                        let (track, beats) = at(&e);
                        if clip_at(track, beats).is_none() {
                            made += 1;
                            let id = ClipId((platform.peer << 20) | made());
                            let clip = Clip { id, track, start_beats: beats.floor(), length_beats: NEW_CLIP_BEATS };
                            run(TimelineAction::AddClip { clip });
                            present(&|p| p.selected = Some(id));
                        }
                    },

                    for n in 1..TRACKS {
                        div { class: "line", style: "top: {f64::from(n) * ROW}px" }
                    }
                    for clip in clips.iter() {
                        ClipBox { key: "{clip.id.0}", clip: *clip, length, me: me.clone(), others: others.clone() }
                    }
                    // Other people's drags and cursors.
                    for (peer, person) in others.iter() {
                        if let Some((_, track, start)) = person.dragging {
                            div {
                                key: "drag-{peer}",
                                class: "ghost",
                                style: "left: {start / length * 100.0}%; top: {f64::from(track) * ROW + 4.0}px; width: {NEW_CLIP_BEATS / length * 100.0}%; border-color: hsl({person.hue} 70% 55%)",
                            }
                        }
                        if let Some((track, beats)) = person.cursor {
                            div {
                                key: "cursor-{peer}",
                                class: "cursor",
                                style: "left: {beats / length * 100.0}%; top: {f64::from(track) * ROW}px; background: hsl({person.hue} 70% 55%)",
                                span { style: "background: hsl({person.hue} 70% 45%)", "{person.name}" }
                            }
                        }
                    }
                }
                if let Some(mirror) = mirror() {
                    Playhead { mirror }
                }
            }

            div { class: "controls",
                if let Some(Mirror { state, clock_offset }) = mirror() {
                    // A button is enabled exactly when the engine would accept its action.
                    button {
                        disabled: state.apply(TransportAction::Play, (now() + clock_offset) as Micros).is_err(),
                        onclick: move |_| send(Frame::Action(TransportAction::Play)),
                        "Play"
                    }
                    button {
                        disabled: state.apply(TransportAction::Stop, (now() + clock_offset) as Micros).is_err(),
                        onclick: move |_| send(Frame::Action(TransportAction::Stop)),
                        "Stop"
                    }
                    button { onclick: move |_| send(Frame::Action(TransportAction::Seek { beats: 0.0 })), "To start" }
                } else {
                    span { class: "hint", "Connecting to the engine…" }
                }
                button { disabled: me.selected.is_none(), onclick: remove_selected, "Remove clip" }
                button { onclick: undo, "Undo" }
                if let Some(Mirror { state, .. }) = mirror() {
                    label {
                        "Tempo "
                        input {
                            r#type: "range", min: "{transport::MIN_BPM}", max: "{transport::MAX_BPM}", value: "{state.bpm}",
                            oninput: move |e| if let Ok(bpm) = e.value().parse() { send(Frame::Action(TransportAction::SetTempo { bpm })) },
                        }
                        " {state.bpm:.0} bpm"
                    }
                }
            }
            p { class: "hint", "Double-click a track to add a clip. Drag a clip to move it. Click the ruler to seek." }
            if let Some(why) = refused() {
                p { class: "refused", onclick: move |_| refused.set(None), "Refused: {why}" }
            }
        }
    }
}

/// One clip. While we drag it, it's drawn where our presence says it is;
/// the document doesn't change until the drop.
#[component]
fn ClipBox(clip: Clip, length: f64, me: Presence, others: Vec<(u64, Presence)>) -> Element {
    let (track, start) = match me.dragging {
        Some((id, track, start)) if id == clip.id => (track, start),
        _ => (clip.track, clip.start_beats),
    };
    // Outlined in the colour of whoever has it selected.
    let selected_by = if me.selected == Some(clip.id) { Some(me.hue) } else { others.iter().find(|(_, p)| p.selected == Some(clip.id)).map(|(_, p)| p.hue) };
    // Always set, so a selection that moves on is overwritten, not left behind.
    let outline = selected_by.map_or("transparent".to_string(), |hue| format!("hsl({hue} 70% 55%)"));
    rsx! {
        div {
            class: "clip",
            style: "left: {start / length * 100.0}%; top: {f64::from(track) * ROW + 4.0}px; width: {clip.length_beats / length * 100.0}%; outline: 2px solid {outline}",
        }
    }
}

#[component]
fn Ruler(length: f64, on_seek: EventHandler<f64>) -> Element {
    let bars = (length / BEATS_PER_BAR) as usize;
    rsx! {
        div {
            class: "ruler",
            onclick: move |e| on_seek.call((e.element_coordinates().x / WIDTH * length).clamp(0.0, length)),
            for n in 0..bars {
                div { class: "bar", style: "left: {n as f64 / bars as f64 * 100.0}%", "{n + 1}" }
            }
        }
    }
}

/// The only thing that re-renders every frame. It asks the transport model
/// where the playhead is at the engine's current time.
#[component]
fn Playhead(mirror: Mirror) -> Element {
    let platform: Platform = use_context();
    let (now, next_frame) = (platform.now_micros, platform.next_frame);
    let mut frame = use_signal(now);
    use_future(move || async move {
        loop {
            next_frame().await;
            frame.set(now());
        }
    });
    let state = mirror.state;
    let beats = state.position_at((frame() + mirror.clock_offset) as Micros);
    let (bar, beat) = ((beats / BEATS_PER_BAR) as u32 + 1, (beats % BEATS_PER_BAR) as u32 + 1);
    rsx! {
        div { class: "playhead", style: "left: {beats / state.length_beats * 100.0}%" }
        div { class: "position", "{bar}.{beat}" }
    }
}

const CSS: &str = r#"
body { margin: 0; background: #12171c; color: #dde5ec; font-family: system-ui, sans-serif; user-select: none; }
main { width: 800px; margin: 2rem auto; }
header { display: flex; align-items: center; gap: 1rem; margin-bottom: .75rem; }
h1 { font-size: 1.1rem; font-weight: 600; color: #7d8b98; margin: 0; }
.people { display: flex; gap: .4rem; margin-left: auto; }
.person { font-size: .75rem; padding: .15rem .55rem; border-radius: 999px; color: white; }
.stage { position: relative; width: 800px; padding-bottom: 3.2rem; }
.ruler { position: relative; height: 24px; background: #181f26; border: 1px solid #26303a; border-bottom: 0; border-radius: 8px 8px 0 0; cursor: pointer; overflow: hidden; }
.bar { position: absolute; top: 0; bottom: 0; border-left: 1px solid #26303a; padding: 4px 6px; font-size: .7rem; color: #7d8b98; pointer-events: none; }
.tracks { position: relative; background: #151b21; border: 1px solid #26303a; border-radius: 0 0 8px 8px; overflow: hidden; cursor: crosshair; }
.tracks > * { pointer-events: none; }
.line { position: absolute; left: 0; right: 0; border-top: 1px solid #222b34; }
.clip { position: absolute; height: 36px; border-radius: 6px; background: #2d6f8e; border: 1px solid #4b9cc0; box-sizing: border-box; }
.ghost { position: absolute; height: 36px; border-radius: 6px; border: 2px dashed; box-sizing: border-box; }
.cursor { position: absolute; width: 2px; height: 44px; }
.cursor span { position: absolute; top: 0; left: 4px; font-size: .65rem; padding: 1px 5px; border-radius: 4px; color: white; white-space: nowrap; }
.playhead { position: absolute; top: 0; height: 201px; width: 2px; margin-left: -1px; background: #4fc2ae; pointer-events: none; }
.position { position: absolute; bottom: 0; left: 0; font: 600 2.2rem ui-monospace, monospace; }
.controls { display: flex; align-items: center; gap: .6rem; }
button { font: inherit; padding: .45rem 1rem; border-radius: 6px; border: 1px solid #26303a; background: #181f26; color: inherit; cursor: pointer; }
button:disabled { opacity: .35; cursor: default; }
label { margin-left: auto; color: #a9b6c2; }
.hint { color: #7d8b98; font-size: .85rem; }
.refused { color: #f08a5d; cursor: pointer; }
"#;
