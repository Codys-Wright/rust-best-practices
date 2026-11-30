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
//! - **Presence** (pointers, tools, selections, marquees, drags in progress,
//!   time selections): in the session, sent at a steady rate, never saved.
//! - **Room** (the transport): mirrored from the engine.
//! - **View** (the gesture this window is in the middle of): a local signal.
//! - **Measurement** (frames per second, re-renders): counted here, shown on
//!   the bottom line and sent to the engine, which reports it. See [`perf`].

pub mod perf;

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use dioxus::prelude::*;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender};
use futures_util::StreamExt;
use perf::FrameMeter;
use session::{Frame, Perf, Presence, Session, Tool};
use timeline::{Clip, ClipId, TRACKS, TimelineAction, TimelineError};
use transport::{Micros, TransportAction, TransportError, TransportState, Update};

const WIDTH: f64 = 800.0;
const ROW: f64 = 44.0;
const RULER: f64 = 25.0;
const BEATS_PER_BAR: f64 = 4.0;
const NEW_CLIP_BEATS: f64 = 4.0;
/// Presence goes out at most once every this many frames: 30 times a second
/// on a 60 Hz screen, however fast the pointer moves.
const PRESENCE_EVERY_FRAMES: u32 = 2;
/// How often we repeat our presence and say what we have (about two seconds).
const HEARTBEAT_FRAMES: u32 = 120;

/// What the screen needs from wherever it's running.
#[derive(Clone)]
pub struct Platform {
    /// What this is running as: "web" or "desktop". Measurements are split by it.
    pub kind: &'static str,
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

/// Something the person asked for that didn't happen. Kept as the error
/// itself, and turned into words only where it's drawn.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
enum Refusal {
    #[error("{0}")]
    Timeline(#[from] TimelineError),
    #[error("{0}")]
    Transport(#[from] TransportError),
}

/// View state: what this window's pointer is in the middle of.
#[derive(Clone, Copy, PartialEq)]
enum Gesture {
    /// Dragging the selection, from this point (rows, beats).
    Drag(f64, f64),
    /// Drawing a marquee, from this corner.
    Marquee(f64, f64),
    /// Selecting time on the ruler, from this beat.
    Time(f64),
}

/// Where a clip is drawn for someone: moved along with their selection while
/// they drag it. Used for our own clips, for other people's ghosts, and for
/// the drop itself, so all three always agree.
fn placed(clip: &Clip, by: &Presence, length: f64) -> (u32, f64) {
    match by.dragging {
        Some((tracks, beats)) if by.selected.contains(&clip.id) => (
            (i64::from(clip.track) + i64::from(tracks)).clamp(0, i64::from(TRACKS) - 1) as u32,
            (clip.start_beats + beats).clamp(0.0, (length - clip.length_beats).max(0.0)),
        ),
        _ => (clip.track, clip.start_beats),
    }
}

fn colour(hue: u16, lightness: u8) -> String {
    format!("hsl({hue} 70% {lightness}%)")
}

fn razor_held(e: &MouseEvent) -> bool {
    e.modifiers().contains(Modifiers::CONTROL) || e.modifiers().contains(Modifiers::META)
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
    let mut refused = use_signal(|| None::<Refusal>);
    let mut gesture = use_signal(|| None::<Gesture>);
    let mut made = use_signal(|| 0u64);
    let mut heartbeat = use_signal(|| 0u32);
    let mut presence_changed = use_hook(|| CopyValue::new(false));

    // Measurement. Not a signal: counting a render mustn't cause one.
    let mut meter = use_hook(|| CopyValue::new(FrameMeter::new(platform.kind, now())));
    let mut perf = use_signal(|| None::<Perf>);
    meter.write().rendered();
    use_future(move || async move {
        loop {
            next_frame().await;
            let report = meter.write().frame(now());
            if let Some(report) = report {
                send(Frame::Perf(report.clone()));
                perf.set(Some(report)); // only the line that shows it re-renders
            }
        }
    });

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
                meter.write().took_in(frames.len());
                for frame in &frames {
                    match frame {
                        Frame::Transport(Update { state, now: engine_now }) => {
                            mirror.set(Some(Mirror { state: *state, clock_offset: *engine_now as f64 - now() }));
                        }
                        Frame::Refused(why) => refused.set(Some((*why).into())),
                        _ => {}
                    }
                }
                let replies = session.write().receive(frames);
                replies.into_iter().for_each(send);
            }
        }
    });

    // Presence out, at a steady rate: the pointer can move a thousand times
    // a second, and everyone else still gets 30 updates.
    use_future(move || async move {
        loop {
            for _ in 0..PRESENCE_EVERY_FRAMES {
                next_frame().await;
            }
            if presence_changed() {
                presence_changed.set(false);
                let frame = session.write().presence_frame();
                send(frame);
            }
        }
    });

    // Now and then: repeat our presence (so newcomers see us), and say what
    // we have (so anything that went missing is sent again).
    use_future(move || async move {
        loop {
            presence_changed.set(true);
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

    // Where the pointer is, in rows and beats. Nothing inside the tracks
    // takes pointer events, so coordinates are always the tracks' own.
    let at = move |e: &MouseEvent| {
        let point = e.element_coordinates();
        ((point.y / ROW).clamp(0.0, f64::from(TRACKS) - 0.001), (point.x / WIDTH * length).clamp(0.0, length))
    };
    let clip_at = move |rows: f64, beats: f64| {
        let timeline = session.read().timeline();
        timeline.clips().iter().rev().find(|c| c.track == rows as u32 && beats >= c.start_beats && beats < c.start_beats + c.length_beats).copied()
    };
    let mut present = move |change: &dyn Fn(&mut Presence)| {
        if session.write().change_presence(change) {
            presence_changed.set(true);
        }
    };
    let mut run = move |actions: &[TimelineAction]| {
        if actions.is_empty() {
            return;
        }
        let done = session.write().execute_all(actions);
        match done {
            Ok(frame) => send(frame),
            Err(why) => refused.set(Some(why.into())),
        }
    };
    let mut new_id = move || {
        made += 1;
        ClipId((platform.peer << 20) | made())
    };

    rsx! {
        style { {CSS} }
        main {
            header {
                h1 { "daw-lite" }
                span { class: "people",
                    span { class: "person", style: "background: {colour(me.hue, 45)}", "{me.name} (you)" }
                    for (peer, person) in others.iter() {
                        span { key: "{peer}", class: "person", style: "background: {colour(person.hue, 45)}", "{person.name}" }
                    }
                }
            }

            div { class: "stage",
                // The ruler: click to seek, drag to select time.
                div {
                    class: "ruler",
                    onmousedown: move |e| gesture.set(Some(Gesture::Time(e.element_coordinates().x / WIDTH * length))),
                    onmousemove: move |e| {
                        let point = e.element_coordinates();
                        let to = (point.x / WIDTH * length).clamp(0.0, length);
                        let selecting = gesture();
                        present(&|p| {
                            // The ruler is above row 0, so its rows are negative.
                            p.cursor = Some(((point.y - RULER) / ROW, to));
                            p.tool = Tool::Time;
                            if let Some(Gesture::Time(from)) = selecting
                                && (to - from).abs() > 0.25
                            {
                                p.time_selection = Some((from.min(to).round(), from.max(to).round()));
                            }
                        });
                    },
                    onmouseup: move |e| {
                        let to = e.element_coordinates().x / WIDTH * length;
                        // A click (no real drag) seeks, and clears the time selection.
                        if let Some(Gesture::Time(from)) = gesture.take()
                            && (to - from).abs() <= 0.25
                        {
                            present(&|p| p.time_selection = None);
                            send(Frame::Action(TransportAction::Seek { beats: to.clamp(0.0, length) }));
                        }
                    },
                    onmouseleave: move |_| {
                        gesture.set(None);
                        present(&|p| p.cursor = None);
                    },
                    for n in 0..(length / BEATS_PER_BAR) as usize {
                        div { class: "bar", style: "left: {n as f64 * BEATS_PER_BAR / length * 100.0}%", "{n + 1}" }
                    }
                }

                div {
                    class: match me.tool {
                        Tool::Razor => "tracks razoring",
                        Tool::Move => "tracks moving",
                        _ => "tracks",
                    },
                    style: "height: {ROW * f64::from(TRACKS)}px",
                    onmousemove: move |e| {
                        let (rows, beats) = at(&e);
                        let (razor, moving) = (razor_held(&e), gesture());
                        present(&|p| {
                            p.cursor = Some((rows, beats));
                            p.tool = match moving {
                                _ if razor => Tool::Razor,
                                Some(Gesture::Drag(..)) => Tool::Move,
                                _ => Tool::Pointer,
                            };
                            match moving {
                                Some(Gesture::Drag(from_rows, from_beats)) => {
                                    p.dragging = Some((rows as i32 - from_rows as i32, (beats - from_beats).round()));
                                }
                                Some(Gesture::Marquee(from_rows, from_beats)) => p.marquee = Some(((from_rows, from_beats), (rows, beats))),
                                _ => {}
                            }
                        });
                    },
                    onmousedown: move |e| {
                        let (rows, beats) = at(&e);
                        let hit = clip_at(rows, beats);
                        let shift = e.modifiers().contains(Modifiers::SHIFT);
                        if razor_held(&e) {
                            // The razor: cut the clip under the pointer, on the quarter beat.
                            if let Some(clip) = hit {
                                let id = new_id();
                                run(&[TimelineAction::SplitClip { id: clip.id, at_beats: (beats * 4.0).round() / 4.0, new_id: id }]);
                            }
                        } else if let Some(clip) = hit {
                            // A clip: select it (Shift adds), and start dragging the selection.
                            present(&|p| {
                                if !p.selected.contains(&clip.id) {
                                    if !shift {
                                        p.selected.clear();
                                    }
                                    p.selected.push(clip.id);
                                }
                                p.dragging = Some((0, 0.0));
                            });
                            gesture.set(Some(Gesture::Drag(rows, beats)));
                        } else {
                            // Empty space: start a marquee.
                            present(&|p| {
                                if !shift {
                                    p.selected.clear();
                                }
                                p.marquee = Some(((rows, beats), (rows, beats)));
                            });
                            gesture.set(Some(Gesture::Marquee(rows, beats)));
                        }
                    },
                    onmouseup: move |_| {
                        let mine = session.read().me().clone();
                        let timeline = session.read().timeline();
                        match gesture.take() {
                            // The drop: every selected clip moves, as one step.
                            Some(Gesture::Drag(..)) => {
                                let moves: Vec<TimelineAction> = timeline
                                    .clips()
                                    .iter()
                                    .filter(|clip| mine.selected.contains(&clip.id))
                                    .filter_map(|clip| {
                                        let (track, start_beats) = placed(clip, &mine, length);
                                        ((track, start_beats) != (clip.track, clip.start_beats)).then_some(TimelineAction::MoveClip { id: clip.id, track, start_beats })
                                    })
                                    .collect();
                                run(&moves);
                            }
                            // The marquee: select what it covers.
                            Some(Gesture::Marquee(..)) => {
                                if let Some(((r0, b0), (r1, b1))) = mine.marquee {
                                    let (top, bottom, left, right) = (r0.min(r1), r0.max(r1), b0.min(b1), b0.max(b1));
                                    let covered: Vec<ClipId> = timeline
                                        .clips()
                                        .iter()
                                        .filter(|c| f64::from(c.track) < bottom && f64::from(c.track + 1) > top && c.start_beats < right && c.start_beats + c.length_beats > left)
                                        .map(|c| c.id)
                                        .collect();
                                    present(&|p| {
                                        for id in &covered {
                                            if !p.selected.contains(id) {
                                                p.selected.push(*id);
                                            }
                                        }
                                    });
                                }
                            }
                            _ => {}
                        }
                        present(&|p| {
                            (p.dragging, p.marquee) = (None, None);
                            if p.tool == Tool::Move {
                                p.tool = Tool::Pointer;
                            }
                        });
                    },
                    onmouseleave: move |_| {
                        gesture.set(None);
                        present(&|p| (p.cursor, p.dragging, p.marquee) = (None, None, None));
                    },
                    ondoubleclick: move |e| {
                        let (rows, beats) = at(&e);
                        if clip_at(rows, beats).is_none() {
                            let id = new_id();
                            run(&[TimelineAction::AddClip { clip: Clip { id, track: rows as u32, start_beats: beats.floor(), length_beats: NEW_CLIP_BEATS } }]);
                            present(&|p| p.selected = vec![id]);
                        }
                    },

                    for n in 1..TRACKS {
                        div { class: "line", style: "top: {f64::from(n) * ROW}px" }
                    }
                    for clip in clips.iter() {
                        ClipBox { key: "{clip.id.0}", clip: *clip, length, me: me.clone(), others: others.clone() }
                    }
                    // Everyone else: one layer each. The layer and what's in it always
                    // exist and are hidden when not in use. Creating and removing
                    // keyed nodes inside this loop crashed Dioxus's diffing.
                    for (peer, person) in others.iter() {
                        PersonLayer { key: "{peer}", person: person.clone(), clips: clips.clone(), length }
                    }
                    // Our own marquee and razor line (the system draws our pointer).
                    // Ours follow the real pointer, so they don't glide.
                    Marquee { corners: me.marquee, length, hue: me.hue, glide: false }
                    div {
                        class: "razor",
                        style: match (me.tool, me.cursor) {
                            (Tool::Razor, Some((rows, beats))) => format!("display: block; left: {}%; top: {}px; background: {}", beats / length * 100.0, rows.floor() * ROW, colour(me.hue, 60)),
                            _ => "display: none".to_string(),
                        },
                    }
                }

                // Time selections, over the ruler and every track.
                for (peer, person) in others.iter() {
                    TimeBand { key: "{peer}", span: person.time_selection, length, hue: person.hue, mine: false }
                }
                TimeBand { span: me.time_selection, length, hue: me.hue, mine: true }
                // Everyone else's pointer, over the ruler and the tracks alike.
                div { class: "pointers", style: "top: {RULER + 1.0}px",
                    for (peer, person) in others.iter() {
                        Pointer { key: "{peer}", at: person.cursor, length, tool: person.tool, name: person.name.clone(), hue: person.hue }
                    }
                }
                if let Some(mirror) = mirror() {
                    Playhead { mirror, clips: clips.clone() }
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
                button {
                    disabled: me.selected.is_empty(),
                    // Removing the whole selection is one step.
                    onclick: move |_| {
                        let selected = session.read().me().selected.clone();
                        let removals: Vec<TimelineAction> = selected.iter().map(|id| TimelineAction::RemoveClip { id: *id }).collect();
                        run(&removals);
                        present(&|p| p.selected.clear());
                    },
                    "Remove"
                }
                button {
                    onclick: move |_| {
                        let frame = session.write().undo();
                        frame.into_iter().for_each(send);
                    },
                    "Undo"
                }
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
            p { class: "hint",
                "Double-click a track to add a clip. Drag a clip to move it; drag empty space to select several (Shift adds). "
                "Hold Ctrl for the razor and click a clip to cut it. Drag along the ruler to select time; click it to seek."
            }
            if let Some(why) = refused() {
                p { class: "refused", onclick: move |_| refused.set(None), "Refused: {why}" }
            }
            PerfLine { perf }
        }
    }
}

/// How this screen has been performing over the last second. Its own
/// component, so a new report re-renders one line and nothing else.
#[component]
fn PerfLine(perf: Signal<Option<Perf>>) -> Element {
    let Some(perf) = perf() else { return rsx! { p { class: "perf", "measuring…" } } };
    let per_second = |count: u32| f64::from(count) / perf.seconds;
    rsx! {
        p { class: if perf.long_frames > 0 { "perf slow" } else { "perf" },
            "{perf.fps():.0} fps · frame {perf.frame_ms:.1} ms, 99% under {perf.frame_p99_ms:.1}, longest {perf.frame_max_ms:.1} · "
            "{perf.long_frames} long · {per_second(perf.renders):.0} renders/s · {per_second(perf.messages_in):.0} messages/s"
        }
    }
}

/// One clip. While we drag our selection it's drawn where our presence says
/// it is; the document doesn't change until the drop.
#[component]
fn ClipBox(clip: Clip, length: f64, me: Presence, others: Vec<(u64, Presence)>) -> Element {
    let (track, start) = placed(&clip, &me, length);
    // Outlined in the colour of whoever has it selected. Always set, so a
    // selection that moves on is overwritten, not left behind.
    let selected_by = if me.selected.contains(&clip.id) { Some(me.hue) } else { others.iter().find(|(_, p)| p.selected.contains(&clip.id)).map(|(_, p)| p.hue) };
    let outline = selected_by.map_or("transparent".to_string(), |hue| colour(hue, 55));
    rsx! {
        div {
            class: "clip",
            style: "left: {start / length * 100.0}%; top: {f64::from(track) * ROW + 4.0}px; width: {clip.length_beats / length * 100.0}%; outline: 2px solid {outline}",
        }
    }
}

/// What's drawn inside the tracks for one other person: the clips they're
/// dragging (as ghosts) and their marquee. These glide between updates in
/// the same way their pointer does, so they stay together.
#[component]
fn PersonLayer(person: Presence, clips: Vec<Clip>, length: f64) -> Element {
    let ghosts: Vec<Clip> = if person.dragging.is_some() { clips.iter().filter(|c| person.selected.contains(&c.id)).copied().collect() } else { Vec::new() };
    rsx! {
        div { class: "layer",
            for clip in ghosts.iter() {
                div {
                    key: "{clip.id.0}",
                    class: "ghost glide",
                    style: "left: {placed(clip, &person, length).1 / length * 100.0}%; top: {f64::from(placed(clip, &person, length).0) * ROW + 4.0}px; width: {clip.length_beats / length * 100.0}%; border-color: {colour(person.hue, 55)}",
                }
            }
            Marquee { corners: person.marquee, length, hue: person.hue, glide: true }
        }
    }
}

/// Someone else's pointer, drawn as the tool they hold: an arrow, a razor
/// line down the track, a text beam on the ruler, or a move cross while they
/// drag clips. Their name sits beside it.
///
/// Every shape is always in the page, and the class picks which one shows.
/// Adding a tool is a variant in `Tool`, a shape here and a line of CSS.
///
/// Every style here states every property it ever sets, in every state.
/// Dioxus doesn't clear a property that drops out of the style text, so a
/// leftover `display: none` would keep the element hidden for good.
#[component]
fn Pointer(at: Option<(f64, f64)>, length: f64, tool: Tool, name: String, hue: u16) -> Element {
    let (class, label) = match tool {
        Tool::Pointer => ("pointer glide tool-pointer", name.clone()),
        Tool::Razor => ("pointer glide tool-razor", format!("{name} · razor")),
        Tool::Time => ("pointer glide tool-time", name.clone()),
        Tool::Move => ("pointer glide tool-move", name.clone()),
    };
    let style = match at {
        // The razor cuts a whole track, so its line starts at the top of the row.
        Some((rows, beats)) if tool == Tool::Razor => format!("display: block; left: {}%; top: {}px", beats / length * 100.0, rows.floor() * ROW),
        Some((rows, beats)) => format!("display: block; left: {}%; top: {}px", beats / length * 100.0, rows * ROW),
        None => "display: none".to_string(),
    };
    let (ink, edge) = (colour(hue, 55), "white");
    rsx! {
        div { class, style,
            svg { class: "arrow", width: "16", height: "20", view_box: "0 0 16 20",
                path { d: "M1 1 L1 15 L4.8 11.6 L7.4 17.6 L9.8 16.5 L7.2 10.7 L12.4 10.7 Z", fill: "{ink}", stroke: "{edge}", stroke_width: "1.2" }
            }
            svg { class: "beam", width: "12", height: "20", view_box: "0 0 12 20",
                path { d: "M2 2 Q6 2 6 5 L6 15 Q6 18 2 18 M10 2 Q6 2 6 5 M6 15 Q6 18 10 18", fill: "none", stroke: "{edge}", stroke_width: "4", stroke_linecap: "round" }
                path { d: "M2 2 Q6 2 6 5 L6 15 Q6 18 2 18 M10 2 Q6 2 6 5 M6 15 Q6 18 10 18", fill: "none", stroke: "{ink}", stroke_width: "2", stroke_linecap: "round" }
            }
            svg { class: "cross", width: "22", height: "22", view_box: "0 0 22 22",
                path { d: "M11 1 L15 6 L12.4 6 L12.4 9.6 L16 9.6 L16 7 L21 11 L16 15 L16 12.4 L12.4 12.4 L12.4 16 L15 16 L11 21 L7 16 L9.6 16 L9.6 12.4 L6 12.4 L6 15 L1 11 L6 7 L6 9.6 L9.6 9.6 L9.6 6 L7 6 Z", fill: "{ink}", stroke: "{edge}", stroke_width: "1.2", stroke_linejoin: "round" }
            }
            div { class: "blade", style: "background: {ink}" }
            span { class: "tag", style: "background: {colour(hue, 45)}", "{label}" }
        }
    }
}

/// A marquee: two opposite corners, each rows and beats. Hidden when there
/// isn't one.
#[component]
fn Marquee(corners: Option<((f64, f64), (f64, f64))>, length: f64, hue: u16, glide: bool) -> Element {
    let style = match corners {
        Some(((r0, b0), (r1, b1))) => format!(
            "display: block; left: {}%; top: {}px; width: {}%; height: {}px; border-color: {}; background: hsl({hue} 70% 55% / .12)",
            b0.min(b1) / length * 100.0,
            r0.min(r1) * ROW,
            (b1 - b0).abs() / length * 100.0,
            (r1 - r0).abs() * ROW,
            colour(hue, 60),
        ),
        None => "display: none".to_string(),
    };
    rsx! {
        div { class: if glide { "marquee glide" } else { "marquee" }, style }
    }
}

/// A span of time someone has selected, over the ruler and every track.
#[component]
fn TimeBand(span: Option<(f64, f64)>, length: f64, hue: u16, mine: bool) -> Element {
    let style = match span {
        Some((from, to)) => format!(
            "display: block; left: {}%; width: {}%; background: hsl({hue} 70% 55% / {}); border-color: {}",
            from / length * 100.0,
            (to - from) / length * 100.0,
            if mine { ".22" } else { ".16" },
            colour(hue, if mine { 60 } else { 55 }),
        ),
        None => "display: none".to_string(),
    };
    rsx! {
        div { class: if mine { "time" } else { "time glide" }, style }
    }
}

/// The only thing that re-renders every frame. It asks the transport model
/// where the playhead is at the engine's current time, and lights the clips
/// under it: the same rule the engine's clip player uses to sound them.
#[component]
fn Playhead(mirror: Mirror, clips: Vec<Clip>) -> Element {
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
    let length = state.length_beats;
    let sounding = |clip: &Clip| state.playing && beats >= clip.start_beats && beats < clip.start_beats + clip.length_beats;
    let shown = |clip: &Clip| if sounding(clip) { "block" } else { "none" };
    rsx! {
        div { class: "pointers", style: "top: {RULER + 1.0}px",
            for clip in clips.iter() {
                div {
                    key: "{clip.id.0}",
                    class: "lit",
                    style: "display: {shown(clip)}; left: {clip.start_beats / length * 100.0}%; top: {f64::from(clip.track) * ROW + 4.0}px; width: {clip.length_beats / length * 100.0}%",
                }
            }
        }
        div { class: "playhead", style: "left: {beats / state.length_beats * 100.0}%; height: {RULER + ROW * f64::from(TRACKS)}px" }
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
.ruler { position: relative; height: 24px; background: #181f26; border: 1px solid #26303a; border-bottom: 0; border-radius: 8px 8px 0 0; cursor: text; overflow: hidden; }
.ruler > * { pointer-events: none; }
.bar { position: absolute; top: 0; bottom: 0; border-left: 1px solid #26303a; padding: 4px 6px; font-size: .7rem; color: #7d8b98; }
.tracks { position: relative; background: #151b21; border: 1px solid #26303a; border-radius: 0 0 8px 8px; overflow: hidden; cursor: default; }
.tracks.razoring { cursor: col-resize; }
.tracks.moving { cursor: move; }
.tracks > * { pointer-events: none; }
.line { position: absolute; left: 0; right: 0; border-top: 1px solid #222b34; }
.clip { position: absolute; height: 36px; border-radius: 6px; background: #2d6f8e; border: 1px solid #4b9cc0; box-sizing: border-box; }
.lit { position: absolute; height: 36px; border-radius: 6px; box-sizing: border-box; border: 1px solid #9fe8da; background: #4fc2ae55; box-shadow: 0 0 12px #4fc2ae99; }
.ghost { position: absolute; height: 36px; border-radius: 6px; border: 2px dashed; box-sizing: border-box; }
.marquee { position: absolute; border: 1px dashed; box-sizing: border-box; }
/* Everything drawn for another person moves the same way, from the same
   update: pointer, marquee, drag ghosts, time selection. Same duration and
   linear easing on every property, so a marquee's corner stays exactly under
   its owner's pointer. */
.glide { transition: left 60ms linear, top 60ms linear, width 60ms linear, height 60ms linear; }
.layer { position: absolute; inset: 0; }
/* Other people's pointers sit over the ruler and the tracks. Row 0 is the
   top of the tracks; the ruler is above it. */
.pointers { position: absolute; left: 1px; right: 1px; height: 0; pointer-events: none; }
.pointer { position: absolute; width: 0; height: 0; }
/* One shape per tool. All are in the page; the tool's class shows its own. */
.pointer svg, .pointer .blade { position: absolute; display: none; }
.tool-pointer .arrow { display: block; left: -1px; top: -1px; }
.tool-time .beam { display: block; left: -6px; top: -10px; }
.tool-move .cross { display: block; left: -11px; top: -11px; }
.tool-razor .blade { display: block; left: -1px; top: 0; width: 2px; height: 44px; }
.pointer .tag { left: 13px; top: 15px; }
.tool-razor .tag { left: 5px; top: 2px; }
.tool-time .tag { left: 9px; top: -8px; }
/* Our own razor line (the system draws the rest of our pointer). */
.razor { position: absolute; width: 2px; margin-left: -1px; height: 44px; }
.tag { position: absolute; font-size: .65rem; padding: 1px 6px; border-radius: 4px; color: white; white-space: nowrap; }
.time { position: absolute; top: 0; height: 201px; border-left: 1px solid; border-right: 1px solid; box-sizing: border-box; pointer-events: none; }
.playhead { position: absolute; top: 0; width: 2px; margin-left: -1px; background: #4fc2ae; pointer-events: none; }
.position { position: absolute; bottom: 0; left: 0; font: 600 2.2rem ui-monospace, monospace; }
.controls { display: flex; align-items: center; gap: .6rem; }
button { font: inherit; padding: .45rem 1rem; border-radius: 6px; border: 1px solid #26303a; background: #181f26; color: inherit; cursor: pointer; }
button:disabled { opacity: .35; cursor: default; }
label { margin-left: auto; color: #a9b6c2; }
.hint { color: #7d8b98; font-size: .85rem; }
.refused { color: #f08a5d; cursor: pointer; }
.perf { color: #56626e; font: .72rem ui-monospace, monospace; margin-top: 1.2rem; }
.perf.slow { color: #f0b45d; }
"#;
