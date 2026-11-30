+++
title = "Measuring a Screen"
weight = 6
+++

A screen has a deadline too: a frame every 16.7 ms on a 60 Hz display. Miss one and the person sees a stutter. So every screen measures itself, always, and the numbers go to the same place as everything else.

Three numbers answer most questions about a UI:

| | What it tells you |
|---|---|
| **Frames**: how many, the usual time between them, the 99% and the longest | is it smooth, and how bad is the worst moment? |
| **Long frames**: ones that took half again as long as usual | how many stutters a person saw |
| **Re-renders of the root, and messages taken in, per second** | *why*: is the screen doing more work than what changed? |

## The meter

A screen runs on one thread, so its meter is plain fields. It's told about each frame, and about once a second it hands back a report and starts again (`examples/daw-lite/apps/ui/src/perf.rs`):

```rust,ignore
pub struct FrameMeter { /* when the last frame was, the time between frames, counts */ }

impl FrameMeter {
    /// The screen's root re-rendered.
    pub fn rendered(&mut self);
    /// Messages were taken in from the session.
    pub fn took_in(&mut self, messages: usize);
    /// Call once per screen refresh. Returns a report when one is due.
    pub fn frame(&mut self, now_micros: f64) -> Option<Perf>;
}
```

Turning the time between frames into a report is a pure function, so the arithmetic is tested without a screen:

```rust
/// The usual frame time, and how many frames took half again as long.
fn stutters(intervals_ms: &mut [f64]) -> (f64, usize) {
    intervals_ms.sort_by(f64::total_cmp);
    let usual = intervals_ms[intervals_ms.len() / 2];
    (usual, intervals_ms.iter().filter(|interval| **interval > usual * 1.5).count())
}

# fn main() {
// 57 normal frames at 60 Hz, and one that took three frames' time.
let mut intervals = vec![16.7; 57];
intervals.push(50.1);
assert_eq!(stutters(&mut intervals), (16.7, 1));
# }
```

Two details that matter:

- **The meter is not reactive state.** It lives in a `CopyValue`, not a signal. If counting a render caused a render, the meter would measure itself.
- **A long gap is a pause, not a slow frame.** A hidden browser tab stops drawing altogether. A gap over a quarter of a second is left out, or every tab switch would count as a stutter.

## Wiring it in

Three lines in the screen's root, and a loop:

```rust,ignore
// examples/daw-lite/apps/ui/src/lib.rs
let mut meter = use_hook(|| CopyValue::new(FrameMeter::new(platform.kind, now())));
let mut perf = use_signal(|| None::<Perf>);
// In the component body, so once per render:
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
```

The report goes two places.

**The bottom line of the screen**, always on, in every build:

```text
60 fps · frame 16.7 ms, 99% under 17.4, longest 17.4 · 0 long · 3 renders/s · 1 messages/s
```

It's its own component, so a new report re-renders that one line. It turns amber when the last second had a long frame.

**The engine**, as a frame like any other. The engine turns it into metrics:

```rust,ignore
// examples/daw-lite/apps/server/src/hub.rs
Some(Frame::Perf(perf)) => {
    tracing::debug!(
        platform = %perf.platform,
        { metric::UI_FPS } = perf.fps(),
        { metric::UI_FRAME_MS } = perf.frame_ms,
        { metric::UI_FRAME_P99_MS } = perf.frame_p99_ms,
        { metric::UI_FRAME_MAX_MS } = perf.frame_max_ms,
        { metric::UI_FRAMES } = u64::from(perf.frames),
        { metric::UI_LONG_FRAMES } = u64::from(perf.long_frames),
        { metric::UI_RENDERS } = u64::from(perf.renders),
        { metric::UI_MESSAGES_IN } = u64::from(perf.messages_in),
        "screen report"
    );
    Vec::new()
}
```

So a browser tab has no telemetry code and makes no extra connection: it already talks to the engine. The desktop app uses the same path. The numbers are **histograms**, because several screens report and a gauge would keep only the last one. They're split by `platform` ("web", "desktop"), which has a handful of values. They're not split by person: that would be a series per visitor (see [Metrics](/observability/metrics/#attributes-splitting-a-metric)).

## What it found on its first day

With the pointer still:

```text
60 fps · frame 16.7 ms, 99% under 17.4, longest 17.4 · 0 long · 3 renders/s · 1 messages/s
```

Moving the pointer across the timeline:

```text
60 fps · frame 16.7 ms, 99% under 17.9, longest 17.9 · 0 long · 91 renders/s · 1 messages/s
```

Still 60 fps with no long frames, so nobody would have noticed. But the screen's root re-rendered **91 times a second**, more than once per frame, because every mouse move writes the pointer position into the session signal that the whole screen reads. With two clips that costs nothing visible. With two thousand it would be the bottleneck.

The fix was to stop treating the session as reactive state. The clips, other people's presence and our own presence each got a signal that changes only when its value does (see [What re-renders](/collaboration/one-session-every-device/#what-re-renders)). The same reading afterwards, moving the pointer:

```text
60 fps · frame 16.7 ms, 99% under 17.8, longest 17.8 · 0 long · 0 renders/s · 1 messages/s
```

| | Root re-renders a second, pointer moving |
|---|---|
| Before | 91 |
| After | 0 |

Both readings came from the same line on the same screen, by doing the same thing. That's the point of having the meter on from the start: the cheap moment to find a problem is before anyone can see it, and a fix isn't a fix until the number moves.

## What these numbers are, and aren't

- **"Frames" are refresh callbacks**, from `requestAnimationFrame` in a browser. They say the screen was *asked* to draw on time. A frame that was asked for on time and then took too long to paint shows up as the next interval being long, which is what "long frames" counts.
- **The desktop app ticks on a 60 Hz timer**, because the webview doesn't expose its refresh. Its frame numbers describe that timer, so they show a blocked UI thread but not a display's real rate.
- **Re-renders counts the root component.** It's the cheapest signal that too much is being redrawn. Finding *which* child is expensive is a job for the browser's profiler, once this number says there's something to find.

## Rules

- **Every screen measures its own frames, in every build**, and shows them.
- **Count the causes as well as the symptom**: re-renders and messages in, next to frames per second.
- **The meter isn't reactive state.** Measuring must not cause the thing it measures.
- **A screen reports through the connection it already has.** The engine turns the report into metrics.
- **Histograms for numbers that several screens report**, split by platform, never by person.
- **Write down what the meter found**, with the two readings, before fixing it.
