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
//! - **Presence**: other people's in the session; our own in a signal here,
//!   sent at a steady rate, never saved.
//! - **Room** (the transport): mirrored from the engine.
//! - **View** (the gesture this window is in the middle of): see [`gesture`].
//! - **Measurement** (frames per second, re-renders): counted here, shown on
//!   the bottom line and sent to the engine, which reports it. See [`perf`].
//!
//! The session itself is not reactive state. What the screen *draws* from
//! it is: the clips, and everyone else's presence, each in its own signal
//! that changes only when its value does. So a pointer moving re-renders a
//! pointer, not the screen.

pub mod gesture;
pub mod perf;

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use dioxus::prelude::*;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender};
use futures_util::StreamExt;
use gesture::{Gesture, Input, placed};
use perf::FrameMeter;
use session::{Cursor, Drag, Frame, Marquee, Perf, Point, Presence, Session, TimeSpan, Tool};
use timeline::{Clip, ClipId, SharedTimeline, TRACKS, Timeline, TimelineAction, TimelineError};
use transport::{Micros, TransportAction, TransportError, TransportState, Update};

const WIDTH: f64 = 800.0;
const ROW: f64 = 44.0;
const RULER: f64 = 25.0;
const BEATS_PER_BAR: f64 = 4.0;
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
    /// Makes this participant's copy of the shared timeline.
    pub document: fn(u64) -> Box<dyn SharedTimeline + Send>,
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

/// What the screen as a whole draws of our own presence: everything except
/// where the pointer is, which changes far more often than any of this.
#[derive(Clone, PartialEq)]
struct Own {
    hue: u16,
    tool: Option<Tool>,
    selected: Vec<ClipId>,
    dragging: Option<Drag>,
    marquee: Option<Marquee>,
    time_selection: Option<TimeSpan>,
}

type Others = Signal<Vec<(u64, Presence)>>;

fn colour(hue: u16, lightness: u8) -> String {
    format!("hsl({hue} 70% {lightness}%)")
}

fn razor_held(e: &MouseEvent) -> bool {
    e.modifiers().contains(Modifiers::CONTROL) || e.modifiers().contains(Modifiers::META)
}

#[component]
pub fn App() -> Element {
    let platform: Platform = use_context();
    let (now, next_frame, peer) = (platform.now_micros, platform.next_frame, platform.peer);
    let out = use_hook(|| CopyValue::new(platform.send.clone()));
    let send = move |frame: Frame| {
        // If the carrier has gone there's nobody left to tell.
        let _ = out.read().unbounded_send(frame.encode());
    };

    // The session, and a copy of its timeline for gestures to look things up in.
    let mut session = use_hook(|| CopyValue::new(Session::new(peer, (platform.document)(peer))));
    let mut timeline = use_hook(|| CopyValue::new(Timeline::default()));
    // What's drawn from the session. Each changes only when its value does.
    let mut clips = use_signal(Vec::<Clip>::new);
    let mut others: Others = use_signal(Vec::new);
    // Our own presence, and the gesture we're in the middle of.
    let mut mine = use_signal(|| Presence::new(peer, platform.name.clone()));
    let mut gesture = use_hook(|| CopyValue::new(None::<Gesture>));
    let mut presence_changed = use_hook(|| CopyValue::new(false));

    let mut mirror = use_signal(|| None::<Mirror>);
    let mut refused = use_signal(|| None::<Refusal>);
    let mut made = use_hook(|| CopyValue::new(0u64));

    // After anything that may have changed the session: update what's drawn
    // from it, and only the parts that really changed.
    let mut redraw = move || {
        let (now_timeline, now_others) = {
            let session = session.read();
            (session.timeline(), session.others())
        };
        if clips.peek().as_slice() != now_timeline.clips() {
            clips.set(now_timeline.clips().to_vec());
            timeline.set(now_timeline);
        }
        if *others.peek() != now_others {
            others.set(now_others);
        }
    };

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
                        // The session takes these in, just below.
                        Frame::Doc(_) | Frame::Presence(_) | Frame::Version(_) => {}
                        // Only the engine acts on these.
                        Frame::Action(_) | Frame::Perf(_) => {}
                    }
                }
                let replies = session.write().receive(frames);
                replies.into_iter().for_each(send);
                redraw();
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
                send(session.read().presence_frame(&mine.peek()));
            }
        }
    });

    // Now and then: repeat our presence (so newcomers see us), say what we
    // have (so anything that went missing is sent again), and look again at
    // who's here (so people who left disappear).
    use_future(move || async move {
        loop {
            send(session.read().presence_frame(&mine.peek()));
            send(session.read().version());
            redraw();
            for _ in 0..HEARTBEAT_FRAMES {
                next_frame().await;
            }
        }
    });

    // Memos: each changes when its value changes, not whenever its source is
    // written. Moving the pointer writes `mine` and changes neither.
    let own = use_memo(move || {
        let me = mine.read();
        Own { hue: me.hue, tool: me.tool(), selected: me.selected.clone(), dragging: me.dragging, marquee: me.marquee, time_selection: me.time_selection }
    });
    let selected_by_others = use_memo(move || others.read().iter().flat_map(|(_, person)| person.selected.iter().map(|id| (*id, person.hue))).collect::<Vec<_>>());

    let length = mirror().map_or(64.0, |m| m.state.length_beats);
    let (own, selected_by_others, clips_now) = (own(), selected_by_others(), clips());

    let mut run = move |actions: &[TimelineAction]| {
        if actions.is_empty() {
            return;
        }
        let done = session.write().execute_all(actions);
        match done {
            Ok(frame) => {
                send(frame);
                redraw();
            }
            Err(why) => refused.set(Some(why.into())),
        }
    };
    let mut new_id = move || {
        let next = made() + 1;
        made.set(next);
        ClipId((peer << 20) | next)
    };
    // Every pointer event goes through one pure function (see `gesture`).
    // It changes the gesture and our presence, and says what should happen.
    let mut handle = move |input: Input| {
        let (mut me, mut current) = (mine.peek().clone(), gesture());
        let outcome = gesture::step(&mut current, &mut me, &timeline.read(), length, input, &mut new_id);
        gesture.set(current);
        let changed = me != *mine.peek();
        if changed {
            mine.set(me);
            presence_changed.set(true);
        }
        run(&outcome.actions);
        if let Some(beats) = outcome.seek_beats {
            send(Frame::Action(TransportAction::Seek { beats }));
        }
    };

    // Where the pointer is, in rows and beats. Nothing inside the tracks or
    // the ruler takes pointer events, so coordinates are always their own.
    let point = move |e: &MouseEvent| {
        let at = e.element_coordinates();
        Point { row: (at.y / ROW).clamp(0.0, f64::from(TRACKS) - 0.001), beats: (at.x / WIDTH * length).clamp(0.0, length) }
    };
    let ruler_beats = move |e: &MouseEvent| (e.element_coordinates().x / WIDTH * length).clamp(0.0, length);

    rsx! {
        style { {CSS} }
        main {
            header {
                h1 { "daw-lite" }
                People { name: platform.name.clone(), hue: own.hue, others }
            }

            div { class: "stage",
                // The ruler: click to seek, drag to select time.
                div {
                    class: "ruler",
                    onmousemove: move |e| handle(Input::RulerMove { beats: ruler_beats(&e), down: (e.element_coordinates().y / (RULER - 1.0)).clamp(0.0, 1.0) }),
                    onmousedown: move |e| handle(Input::RulerPress { beats: ruler_beats(&e) }),
                    onmouseup: move |e| handle(Input::RulerRelease { beats: ruler_beats(&e) }),
                    onmouseleave: move |_| handle(Input::RulerLeave),
                    for n in 0..(length / BEATS_PER_BAR) as usize {
                        div { class: "bar", style: "left: {n as f64 * BEATS_PER_BAR / length * 100.0}%", "{n + 1}" }
                    }
                }

                div {
                    class: match own.tool {
                        Some(Tool::Razor) => "tracks razoring",
                        Some(Tool::Move) => "tracks moving",
                        Some(Tool::Pointer) | None => "tracks",
                    },
                    style: "height: {ROW * f64::from(TRACKS)}px",
                    onmousemove: move |e| handle(Input::Move { at: point(&e), razor: razor_held(&e) }),
                    onmousedown: move |e| handle(Input::Press { at: point(&e), razor: razor_held(&e), shift: e.modifiers().contains(Modifiers::SHIFT) }),
                    onmouseup: move |_| handle(Input::Release),
                    onmouseleave: move |_| handle(Input::Leave),
                    ondoubleclick: move |e| handle(Input::DoubleClick { at: point(&e) }),

                    for n in 1..TRACKS {
                        div { class: "line", style: "top: {f64::from(n) * ROW}px" }
                    }
                    for clip in clips_now.iter() {
                        ClipBox {
                            key: "{clip.id.0}",
                            // While we drag our selection it's drawn where our presence
                            // says it is; the document doesn't change until the drop.
                            at: placed(clip, &own.selected, own.dragging, length),
                            length_beats: clip.length_beats,
                            length,
                            // Outlined in the colour of whoever has it selected.
                            outline: if own.selected.contains(&clip.id) { Some(own.hue) } else { selected_by_others.iter().find(|(id, _)| *id == clip.id).map(|(_, hue)| *hue) },
                        }
                    }
                    OthersInTracks { others, clips, length }
                    // Our own marquee and razor line (the system draws our pointer).
                    // Ours follow the real pointer, so they don't glide.
                    MarqueeBox { marquee: own.marquee, length, hue: own.hue, glide: false }
                    OwnRazor { mine, length }
                }

                OthersOverStage { others, length }
                TimeBand { span: own.time_selection, length, hue: own.hue, mine: true }
                if let Some(mirror) = mirror() {
                    Playhead { mirror, clips: clips_now.clone() }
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
                    disabled: own.selected.is_empty(),
                    // Removing the whole selection is one step.
                    onclick: move |_| {
                        let removals: Vec<TimelineAction> = mine.peek().selected.iter().map(|id| TimelineAction::RemoveClip { id: *id }).collect();
                        run(&removals);
                        mine.write().selected.clear();
                        presence_changed.set(true);
                    },
                    "Remove"
                }
                button {
                    onclick: move |_| {
                        let undone = session.write().undo();
                        if let Some(frame) = undone {
                            send(frame);
                            redraw();
                        }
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

/// Who's here. Its own component: it re-renders when someone's presence
/// changes, and nothing else does.
#[component]
fn People(name: String, hue: u16, others: Others) -> Element {
    let others = others();
    rsx! {
        span { class: "people",
            span { class: "person", style: "background: {colour(hue, 45)}", "{name} (you)" }
            for (peer, person) in others.iter() {
                span { key: "{peer}", class: "person", style: "background: {colour(person.hue, 45)}", "{person.name}" }
            }
        }
    }
}

/// One clip, where it's drawn now.
#[component]
fn ClipBox(at: (u32, f64), length_beats: f64, length: f64, outline: Option<u16>) -> Element {
    let (track, start) = at;
    // The outline is always set, so a selection that moves on is
    // overwritten, not left behind.
    let outline = outline.map_or("transparent".to_string(), |hue| colour(hue, 55));
    rsx! {
        div {
            class: "clip",
            style: "left: {start / length * 100.0}%; top: {f64::from(track) * ROW + 4.0}px; width: {length_beats / length * 100.0}%; outline: 2px solid {outline}",
        }
    }
}

/// What's drawn inside the tracks for everyone else: one layer per person.
/// The layers and what's in them always exist and are hidden when not in
/// use. Creating and removing keyed nodes inside this loop crashed
/// Dioxus's diffing.
#[component]
fn OthersInTracks(others: Others, clips: Signal<Vec<Clip>>, length: f64) -> Element {
    let (others, clips) = (others(), clips());
    rsx! {
        for (peer, person) in others.iter() {
            PersonLayer { key: "{peer}", person: person.clone(), clips: clips.clone(), length }
        }
    }
}

/// One other person, inside the tracks: the clips they're dragging (as
/// ghosts) and their marquee. These glide between updates in the same way
/// their pointer does, so they stay together.
#[component]
fn PersonLayer(person: Presence, clips: Vec<Clip>, length: f64) -> Element {
    let ghosts: Vec<Clip> = if person.dragging.is_some() { clips.iter().filter(|c| person.selected.contains(&c.id)).copied().collect() } else { Vec::new() };
    rsx! {
        div { class: "layer",
            for clip in ghosts.iter() {
                div {
                    key: "{clip.id.0}",
                    class: "ghost glide",
                    style: "left: {placed(clip, &person.selected, person.dragging, length).1 / length * 100.0}%; top: {f64::from(placed(clip, &person.selected, person.dragging, length).0) * ROW + 4.0}px; width: {clip.length_beats / length * 100.0}%; border-color: {colour(person.hue, 55)}",
                }
            }
            MarqueeBox { marquee: person.marquee, length, hue: person.hue, glide: true }
        }
    }
}

/// Everyone else, over the ruler and the tracks alike: their time
/// selections and their pointers.
#[component]
fn OthersOverStage(others: Others, length: f64) -> Element {
    let others = others();
    rsx! {
        for (peer, person) in others.iter() {
            TimeBand { key: "{peer}", span: person.time_selection, length, hue: person.hue, mine: false }
        }
        div { class: "pointers", style: "top: {RULER + 1.0}px",
            for (peer, person) in others.iter() {
                Pointer { key: "{peer}", cursor: person.cursor, length, name: person.name.clone(), hue: person.hue }
            }
        }
    }
}

/// Our own razor line. It reads our presence directly, so it's the one
/// thing that re-renders every time our pointer moves.
#[component]
fn OwnRazor(mine: Signal<Presence>, length: f64) -> Element {
    let me = mine.read();
    let style = match me.cursor {
        Some(Cursor::Tracks { at, tool: Tool::Razor }) => format!("display: block; left: {}%; top: {}px; background: {}", at.beats / length * 100.0, at.row.floor() * ROW, colour(me.hue, 60)),
        Some(Cursor::Tracks { tool: Tool::Pointer | Tool::Move, .. } | Cursor::Ruler { .. }) | None => "display: none".to_string(),
    };
    rsx! { div { class: "razor", style } }
}

/// Someone else's pointer, drawn as what it would do where it is: an arrow,
/// a razor line down the track, a move cross while they drag clips, or a
/// text beam on the ruler. Their name sits beside it.
///
/// Every shape is always in the page, and the class picks which one shows.
/// Adding a tool is a variant in `Tool`, a shape here and a line of CSS.
///
/// Every style here states every property it ever sets, in every state.
/// Dioxus doesn't clear a property that drops out of the style text, so a
/// leftover `display: none` would keep the element hidden for good.
#[component]
fn Pointer(cursor: Option<Cursor>, length: f64, name: String, hue: u16) -> Element {
    let place = |beats: f64, top: f64| format!("display: block; left: {}%; top: {}px", beats / length * 100.0, top);
    let (class, label, style) = match cursor {
        Some(Cursor::Tracks { at, tool: Tool::Pointer }) => ("pointer glide tool-pointer", name.clone(), place(at.beats, at.row * ROW)),
        // The razor cuts a whole track, so its line starts at the top of the row.
        Some(Cursor::Tracks { at, tool: Tool::Razor }) => ("pointer glide tool-razor", format!("{name} · razor"), place(at.beats, at.row.floor() * ROW)),
        Some(Cursor::Tracks { at, tool: Tool::Move }) => ("pointer glide tool-move", name.clone(), place(at.beats, at.row * ROW)),
        // This layer's top is the top of the tracks; the ruler is above it.
        Some(Cursor::Ruler { beats, down }) => ("pointer glide tool-time", name.clone(), place(beats, down * (RULER - 1.0) - RULER)),
        None => ("pointer glide tool-pointer", name.clone(), "display: none".to_string()),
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

/// A marquee. Hidden when there isn't one.
#[component]
fn MarqueeBox(marquee: Option<Marquee>, length: f64, hue: u16, glide: bool) -> Element {
    let style = match marquee {
        Some(Marquee { from, to }) => format!(
            "display: block; left: {}%; top: {}px; width: {}%; height: {}px; border-color: {}; background: hsl({hue} 70% 55% / .12)",
            from.beats.min(to.beats) / length * 100.0,
            from.row.min(to.row) * ROW,
            (to.beats - from.beats).abs() / length * 100.0,
            (to.row - from.row).abs() * ROW,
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
fn TimeBand(span: Option<TimeSpan>, length: f64, hue: u16, mine: bool) -> Element {
    let style = match span {
        Some(TimeSpan { from_beats, to_beats }) => format!(
            "display: block; left: {}%; width: {}%; background: hsl({hue} 70% 55% / {}); border-color: {}",
            from_beats / length * 100.0,
            (to_beats - from_beats) / length * 100.0,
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
