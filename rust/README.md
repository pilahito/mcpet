# MascotaIA

Mascota de escritorio en **Rust** para **Linux/TitanOS** (Wayland/Hyprland)
que muestra qué están haciendo tus agentes de IA: trabajando, esperando
tu respuesta, error, en reposo o terminado, con burbuja de mensaje,
recordatorios locales y contador de tokens honesto.

Es una **implementación propia inspirada en la idea** de
[McPet](https://github.com/songconmaisaix31-design/mcpet) (mascota MCP
para Windows en Python). McPet no tiene licencia de proyecto, así que
**no se ha copiado su código ni sus imágenes**: MascotaIA está escrita
desde cero en Rust y su arte es propio: sprites chibi generados para MascotaIA y mascotas vectoriales dibujadas en código.
El catálogo de mascotas existentes investigadas, con licencias e ideas
aprovechadas, está en [docs/CATALOGO-MASCOTAS.md](docs/CATALOGO-MASCOTAS.md).

## Qué hace

- Ventana mascota siempre visible, transparente si el compositor lo
  permite, sin bordes y arrastrable; clic para cambiar su expresión de cara,
  botón ▢ para el panel, clic derecho para cambiar de mascota o cerrar.
- **10 mascotas sprite chibi reales** con un frame por estado
  (reposo, trabajando, esperando, error y terminado): **Sirvienta
  Azul** con bandeja, **Robotita**, **Gatita**, **Zorrita**,
  **Dragonita**, **Fantasmita**, **Conejita**, **Brujita**, **Pirata**
  y **Astronauta**, arte propio generado para MascotaIA en
  `assets/sprites/`, con animación
  por estado (rebota trabajando, se balancea esperando, tiembla en
  error, respira en reposo y salta al terminar), selector con vista
  previa real y **tamaño ajustable** (140–340 px). Se mantienen las
  6 mascotas vectoriales de la 0.1.0 como opción.
- **Poses de cara y expresiones** (0.4.0): cada mascota sprite tiene
  **6 primeros planos de cara** en `assets/caras/` — feliz, guiño,
  sorprendida, dormida, enfadada y concentrada. La burbuja muestra la
  cara según el estado del agente (trabajando → concentrada, esperando
  → sorprendida, error → enfadada, reposo → dormida, terminado →
  feliz), el selector enseña cara y cuerpo, un **clic en la mascota
  rota su expresión** unos segundos y en el panel puedes elegir la
  expresión que quieras hasta que el agente cambie de estado.
- **Servidor MCP propio por stdio** en el mismo binario (`mascota-ia mcp`)
  para que los agentes avisen de su estado, registren tokens y creen
  recordatorios. Agentes conocidos: **Claude**, **agy (Google
  Antigravity)**, Codex, Gemini CLI, Cursor, OpenCode y cualquier otro
  cliente MCP. Guía paso a paso en
  [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md).
- **Recordatorios locales** con aviso en la burbuja y `notify-send` si
  está disponible.
- **Contador de uso/tokens local** con fuente y hora. Si ningún agente
  ha registrado cifras, dice **«Sin lectura»**: nunca se inventan datos.
- **Español (es-ES) completo**, con English y 中文 (zh-CN) seleccionables.
- Sin cuentas, sin nube obligatoria, sin pagos ni pedidos de comida.
  Todo se guarda en tu PC: estado en `~/.local/state/mascota-ia/` y
  ajustes en `~/.config/mascota-ia/`.

## Uso

```bash
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia                 # la mascota en el escritorio
mascota-ia doctor          # comprobación honesta de estado y rutas
mascota-ia avisar agy esperando "¿Sigo con la release?"
mascota-ia mcp             # servidor MCP (lo arranca el agente)
```

Conectar Claude: `claude mcp add mascota-ia -- mascota-ia mcp`
Conectar agy: `agy mcp add mascota-ia mascota-ia mcp`
Detalle y otros agentes en [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md).

## Hyprland: siempre visible

En Wayland/Hyprland, «siempre encima» y la posición no siempre las
respeta el compositor. Si la mascota queda detrás o con fondo, añade a
tu configuración de Hyprland:

```ini
windowrulev2 = float, class:^(mascota-ia)$
windowrulev2 = pin, class:^(mascota-ia)$
windowrulev2 = noborder, class:^(mascota-ia)$
windowrulev2 = noshadow, class:^(mascota-ia)$
```

`pin` la mantiene visible en todos los escritorios. La transparencia
depende del compositor y de que la ventana se cree con alfa, como hace
MascotaIA.

## Estado honesto

- Tests de modelo, MCP, idiomas y catálogo: pasan en el entorno de
  compilación (`cargo test`).
- La ventana en TitanOS/Hyprland está **«Sin verificar»** hasta probarla
  en el PC: transparencia, siempre visible, arrastre y avisos.
  Prueba exacta: `cargo run --release`, comprobar que la mascota flota
  sin fondo, arrastrarla, `mascota-ia avisar claude trabajando "Prueba"`
  en otra terminal y ver la burbuja cambiar; luego conectar Claude o
  agy por MCP y pedirle que avise con `mascota_estado`.

## Licencia y créditos

MIT. Arte propio; dependencias con sus licencias en
[CREDITOS.md](CREDITOS.md). Proyectos que inspiraron ideas, con autor,
URL y licencia, en [docs/CATALOGO-MASCOTAS.md](docs/CATALOGO-MASCOTAS.md).
