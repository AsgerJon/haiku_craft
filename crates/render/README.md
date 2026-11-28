# haiku_render

Status: plan (wave W5). Contract: `docs/architecture.md` sections 3.9
and 8.

## Purpose

Software rendering into a `u32` framebuffer with a depth buffer:
camera, light map, chunk meshing on worker threads, sky with sun,
moon, stars, clouds, fog, entity box models, HUD, a built-in bitmap
font, GUI painting for haiku_game screens, and PNG screenshots. All
art is procedural.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.8.1 | MUST | Overworld sky |
| 12.5.1 to 12.5.5, 12.5.8, 12.5.9 | MUST | HUD layout |
| 12.8.2, 12.8.3, 12.12 | MUST | font, camera |
| 13.1, 13.2.1 to 13.2.3, 13.4 (v1), 13.6.1 | MUST | own palette (R21) |
| 12.5.7, 12.5.11, 12.8.1, 12.12 smoothing | SHOULD | |
| 13.3, 13.4.4, 13.5 subset, 13.6.2 underwater | SHOULD | |

## Public API outline

`Renderer`, `RenderSettings`, `RenderStats`, `Scene`, `Camera`,
`Framebuffer`, `HudState`, `ChatLineView`, `GuiPainter`,
`ScreenshotError`, `write_png`.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
