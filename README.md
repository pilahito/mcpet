# MascotaIA — fork de McPet, proyecto principal en Rust

Fork de [songconmaisaix31-design/mcpet](https://github.com/songconmaisaix31-design/mcpet)
mantenido en la cuenta de David (**pilahito**).

**La versión Rust es el proyecto principal de este fork**: vive en
[`rust/`](rust/) como **MascotaIA**, es la que se desarrolla, se
publica en releases y se instala en Linux/TitanOS, y no usa Python.
David decidió quitar el Python original del fork para que **Rust sea
el lenguaje principal** del repositorio: la lista exacta de ficheros
a borrar está en [`BORRAR-PYTHON.md`](BORRAR-PYTHON.md) y el borrado se
ejecuta en GitHub tras enseñar las fotos de la 0.11.0. El original
sigue vivo y atribuido en su repositorio, enlazado arriba. Qué funciones del original ya
cubre Rust y cuáles no (McDonald's, Luckin, nutrición y saldos de
cuentas no se portan, a propósito) está documentado con honestidad en
[`rust/docs/RUST-PRINCIPAL.md`](rust/docs/RUST-PRINCIPAL.md).

McPet original es una mascota de escritorio MCP en Python/PySide6 para
Windows que vigila sesiones de agentes IA, uso de tokens y recordatorios,
con animación según el estado del agente. Gracias a su autor por la idea
y por publicarla: este fork parte de ella y la lleva a otro terreno.

## Qué añade este fork

Todo el proyecto vive en **[`rust/`](rust/)**: MascotaIA es 100% Rust,
sin Python.

En `rust/` está **MascotaIA**, una implementación propia en Rust:

- **Linux/TitanOS** (Wayland/Hyprland): ventana mascota siempre visible,
  transparente si el compositor lo permite, sin bordes y arrastrable.
- **Español (es-ES), English y 中文 (zh-CN) completos**, con detección
  del idioma del sistema y selector guardado.
- **Botones kawaii sticker (0.9.0)**: 20 stickers anime ilustrados propios con contorno blanco,
  brillo cristal, sombra flotante, etiqueta en pastilla y rebote elástico en menú radial, burbuja, panel y
  ajustes; desactivable a botones normales. es/en/zh-CN.
- **Menús avanzados e interfaz (0.7.0)**: menú radial con clic derecho y submenús, menú principal por secciones con buscador, acciones rápidas en la burbuja, 5 temas, atajos visibles y bandeja opcional con yad; es/en/zh-CN y desactivable.
- **Suelta por la pantalla, sin pestaña (0.9.0)**: al abrir solo se ve
  la mascota flotando con su burbuja pequeña; el panel solo aparece con
  clic derecho o botón ▢ y al cerrarlo queda solo ella. Pasea por las
  esquinas y tiene click-through opcional (F8 / `mascota-ia interactuar`).
- **16 mascotas sprite chibi reales** (MascotaIA 0.11.0) con un frame por
  estado: Sirvienta Azul, Robotita, Gatita, Zorrita, Dragonita,
  Fantasmita, Conejita, Brujita, Pirata, Astronauta, Pingüinita, Osita Panda, Ranita, Unicornia, Sirenita y Abejita, arte propio
  generado para el proyecto, selector con vista previa y tamaño
  ajustable; más las 6 mascotas vectoriales de la 0.1.0 como opción.
- **Poses de cara y expresiones**: 6 primeros planos por mascota
  (feliz, guiño, sorprendida, dormida, enfadada y concentrada); la
  burbuja muestra la cara según el estado del agente, el selector
  enseña cara y cuerpo, y un clic en la mascota rota su expresión.
- **Servidor MCP propio por stdio** para que los agentes avisen de su
  estado, registren tokens y creen recordatorios. Agentes conocidos:
  **Claude**, **agy (Google Antigravity)**, Codex, Gemini CLI, Cursor,
  OpenCode y cualquier otro cliente MCP.
- **Emociones y vida**: 10 emociones con símbolos flotantes ♥ ★,
  frases, parpadeo, respiración, modo cariño al mantener pulsado y
  sonidos suaves opcionales desactivados por defecto.
- **Panel Conexiones**: agy/Google, Gemini CLI, Claude, Codex y otros
  MCP con estado honesto o «Sin lectura», sin pedir contraseñas ni leer
  tokens. Google en agy usa tu cuota y no da clave API; la clave de
  Gemini se crea en AI Studio y se guarda solo en tu PC (600).
- **Actualización desde la app** con confirmación expresa, minijuegos
  Tetris mini y Pong de píxeles con la mascota, paseo por esquinas,
  modo rendimiento, pomodoro, reloj, varias mascotas y ropa de
  temporada, todo desactivable.
- **Clima y hora local vivos (0.10.0)**: al activarlo la mascota pide «Coloca tu ciudad o código postal», eliges tu ciudad de la lista para confirmar (Open-Meteo, sin clave) y se guarda solo en tu PC, editable y borrable, sin rastreo; ubicación escrita por ti y
  Open-Meteo sin clave: lluvia con paraguas, sol con gafas, nieve con
  bufanda, noche con luna, cumpleaños, batería baja, CPU caliente y
  música sonando.
- **Recordatorios locales** y **contador de tokens honesto**, con fuente
  y hora, o «Sin lectura» si ningún agente ha registrado cifras.
- Sin cuentas, sin nube obligatoria, sin pagos ni pedidos de comida.

Uso rápido:

```bash
cd rust
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia                 # la mascota en el escritorio
claude mcp add mascota-ia -- mascota-ia mcp   # conectar Claude
agy mcp add mascota-ia mascota-ia mcp         # conectar agy (Antigravity)
```

Guía completa en [`rust/README.md`](rust/README.md) y conexión por agente
en [`rust/docs/CONECTAR-AGENTES.md`](rust/docs/CONECTAR-AGENTES.md).

## Créditos

- Proyecto original: **McPet**, de
  [songconmaisaix31-design](https://github.com/songconmaisaix31-design/mcpet).
  La idea de la mascota MCP que vigila agentes, tokens y recordatorios
  es suya.
- Mascotas existentes investigadas para copiar ideas (OpenPets,
  Antigravity Pet, PlayPets y otras), con autor, URL y licencia, en
  [`rust/docs/CATALOGO-MASCOTAS.md`](rust/docs/CATALOGO-MASCOTAS.md).

## Nota honesta de licencia

El repositorio original de McPet **no declara licencia de proyecto**:
sin una licencia, el código original queda con todos los derechos
reservados por su autor. Por eso este fork:

- El código Python original se retira del fork por decisión de David,
  sin reclamar derechos sobre él; sigue en el repositorio de su autor.
- **No copia** código ni imágenes del original en la parte nueva:
  MascotaIA (`rust/`) es una implementación propia escrita desde cero,
  con arte propio, y ese código nuevo se publica con licencia **MIT**
  (ver [`rust/LICENSE`](rust/LICENSE)).
- Si el autor original añade una licencia a McPet o pide cambios en
  este fork, se atenderá su decisión.
