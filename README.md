# Sinter Kit (Blood)

An open-source **100% Blood SDK** for building professional audio applications and instruments, built directly on Blood's official packages (`pkg/ui`, `pkg/audio`, `pkg/yaml`, `pkg/verify`) and typed effects.

## Workspace layout (Phase 1 — Core SDK)

- `pkg/sinter_protocol`: opaque IDs, physical/normalized `ParamSpec` curves, sample-accurate `EngineEvent`, and `AudioTelemetry`.
- `pkg/sinter_synth`: real-time safe `SynthEngine` and `AudioEffect` traits, fixed-capacity `VoiceManager` (stealing + choke groups), AHDSR `Envelope`, `ParamSmoother`, `Lfo`, `ModMatrix`, and `assert_engine_contract`.
- `pkg/sinter_logic`: `Tempo`, `TimeSignature`, `MusicalPosition`, `Transport`, serializable `Project`/`Track`/`Clip`/`Note` document (`std.json` + `std.sys.Fs`), `History` undo/redo with gesture coalescing, and `MidiLearn`.
- `pkg/sinter_ui`: hardware UI SDK over Blood's `pkg/ui` (`HardwareTheme` with single light direction per theme, pure gesture math, `VuBallistics`, zero-alloc canvas painters for knobs, faders, VU meters, and LEDs, plus declarative `PanelSpec`).
- `pkg/sinter_sdk`: unified facade with declarative panel JSON and offline WAV bounce over `audio.core`.
- `apps/hello_synth`: vertical-slice polyphonic subtractive synth using `sinter_synth` + `audio.dsp.LadderFilter` + `sinter_ui` + `ui.app`.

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
