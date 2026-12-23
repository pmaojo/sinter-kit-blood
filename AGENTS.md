# Sinter Kit Blood — Normas del repositorio

- **Máximo 300 líneas por fichero `.blood`.** Si un fichero crece, se divide por responsabilidad antes de seguir.
- **100% Blood idiomático**: nos apoyamos en los paquetes oficiales de Blood (`pkg/ui`, `pkg/audio`, `pkg/yaml`, `pkg/svg`, `pkg/verify`) en lugar de reimplementar renderers, WAV/FFT o parsers.
- **Seguridad en tiempo real (audio)**: cero asignaciones en heap y cero bloqueos en `process_block`. Los efectos de I/O (`std.sys.Fs`, etc.) no entran en la ruta de audio.
- **Calidad**: todo paquete debe pasar `blood check` y `blood test`. Los widgets sobre `pkg/ui` deben respetar los límites de canvas (`CTX_STROKES = 256`, `CTX_TRIS = 128`) y pasar `ui.lint_layout`.
- **Sin assets de terceros**: todo dibujo vectorial es procedural con una dirección de luz coherente por tema.
