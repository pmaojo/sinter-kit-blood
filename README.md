# Sinter Kit (Blood)

An open-source **100% Blood SDK** for building professional audio applications and instruments, built directly on Blood's official packages (`pkg/ui`, `pkg/audio`, `pkg/yaml`, `pkg/verify`) and typed effects.

## Workspace layout (Phases 1–4)

- `pkg/sinter_protocol`: opaque IDs, physical/normalized `ParamSpec` curves, sample-accurate `EngineEvent`, and `AudioTelemetry`.
- `pkg/sinter_synth`: real-time safe `SynthEngine` and `AudioEffect` traits, fixed-capacity `VoiceManager` (stealing + choke groups), AHDSR `Envelope`, `ParamSmoother`, `Lfo`, `ModMatrix`, and `assert_engine_contract`.
- `pkg/sinter_dsp`: zero-allocation ADAA tanh waveshaper, RBJ `Biquad` with exact `magnitude_db` EQ response, and fractional `StereoDelay` complementing Blood's `pkg/audio`.
- `pkg/sinter_engine`: multi-channel `MixerBus` with equal-power pan, solo-in-place, mute, and per-channel + master metering.
- `pkg/sinter_graph`: declarative `AudioGraphSpec`, topological compiler (rejecting undeclared cycles, allowing `feedback: true` 1-block delay edges), and zero-allocation `GraphRuntime`.
- `pkg/sinter_logic`: `Tempo`/`TimeSignature`/`MusicalPosition`, `Transport`, serializable `Project`/`Track`/`Clip`/`Note` document (`std.json` + `std.sys.Fs`), `History` undo/redo with coalescing, `MidiLearn`, scales/chords/voice leading, Euclidean/polymeter/conditional sequencers, `Arpeggiator`, `ClockDivider`, `MidiFxChain`, `AutomationPlayer` (`Read`/`Touch`/`Latch`/`Write`) + `WarpMarker`s, `SessionGrid`, and `sample_edit`.
- `pkg/sinter_ui`: hardware UI SDK over Blood's `pkg/ui` with 6 themes (`studio_dark`, `classic_synth`, `west_coast`, `orbital_poly`, `micro_graphite`, `modern_flat`), pure gesture math, `VuBallistics`, SVG exporter, hardware controls (`knob`, `fader`, `vu_meter`, `led`, `xy_pad`, `step_row`, `piano_keyboard`, `rotary_selector`), and editors (`ahdsr_editor`, `eq_curve_display`, `waveform_display`, Bézier `patchbay`).
- `pkg/sinter_sdk`: unified facade with declarative panel JSON and offline WAV bounce over `audio.core`.
- `apps/hello_synth`: vertical-slice polyphonic subtractive synth using `sinter_synth` + `audio.LadderFilter` + `sinter_ui` + `ui.app`.

## Quick start

```sh
blood pkg lock
blood load .
blood check
blood test
```

To run the desktop UI demo (macOS Metal, or Linux with `wgpu-native` v29):

```sh
blood run hello_synth.main
```

## License

Dual MIT OR Apache-2.0.
