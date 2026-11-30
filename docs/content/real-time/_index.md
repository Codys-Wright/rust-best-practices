+++
title = "Real-time"
weight = 200
+++

Code with a deadline: an audio block, a video frame, a lighting tick. It runs on one thread, on time, every time, so it can't allocate, lock or wait. These pages cover how that code is shaped, how the rest of the app talks to it, and how its state reaches a UI, another application and hardware without anyone polling.

Every example comes from `examples/daw-lite`: one transport, shown on a Dioxus timeline, sent out as OSC and as MIDI clock, driven by [actions](/actions/), with a clip player that plays the shared timeline as MIDI notes.
