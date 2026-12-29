# The sky: evening light, weather and rainbows

Design of 28 December 2026 for the owner's request: "beautiful colours
between the sun and clouds during sunrise and sunset. Also add weather
matching the present cloud patterns, shapes and colours. Finally, add
rainbows!" The twilight is built and switched on (R710, R712 to R714, R718).
The weather and the rainbows are not built yet; 8.8 says what is left. The
design joins two others and the notes of a critic, whose eighteen points are
answered in section 10.

W stands for the working folder of the lead. The reference is
`W/skyview/sky_final.py`, with `weather_levels.py` (how the weather goes),
`sky_drops.py` (drops), `rainbow.py` (optics), `twilight_keys.py` and
`twilight_tones.py` (colours and times). `check_final.py` holds all of it
against the rules below: what it says in numbers stands in this text, and the
shader texts of section 9 were run by it word for word, as text in double
precision, against the reference.

Every figure of the look is our own (APPROX) where no line of the document is
named. L numbers are lines of cleanroom-game-description.md.

## 1. What one will see

The sun comes down to the edge of the world and its light goes through the
clouds you know. The rim of each cloud that faces the sun burns gold, the
light turns coral and rose on its way through, and the far side lies in
violet. Shafts of light fan out through the gaps. The sun has a white hot
heart and sinks into the water. Gold climbs down into orange and red, and the
night comes up out of the east and takes the clouds one after the other,
those over the sunset last. Turn around, and a rose band stands over the blue
shadow of the world, with the moon in it. The far hills, the lakes and the
sea of mist under a flyer go along. No two evenings are the same: some are
fiery, some pastel, some amber, and mornings are cooler and clearer.

When rain is on its way, these same clouds begin to swell. Neighbours grow
together, heads rise, the flat undersides go dark, and two minutes later the
rain falls out of them, in grey curtains that lean with the wind. It rains
under these clouds and not beside them. You see a shower stand over the
hills, you hear it come, and you can walk or fly out of it into the sun. In
the evening the curtains are gold and rose. Sometimes the showers close to
one grey sky, and then it tears open again. A thunderstorm comes as a dark
wall with white towers over it; lightning lights a tower from inside, now and
then a bolt goes down, and the thunder comes later the farther away it was.
Over cold land it snows, slowly and without a sound. Over the desert the rain
hangs in the air and never arrives.

And when the sun shines on falling rain, a rainbow stands opposite of it, red
outside and violet inside, with a faint second one around it. Every rain ends
in showers, so the best time is the last of a rain and the two minutes after
it, with a low sun. Whoever flies under the clouds sees a whole ring.

When it is neither evening nor morning and no rain is about, the sky is the
one of today, to the pixel.

Pictures, in `W/skyview/out/`: show_1_sunset, show_2_course,
show_3_away_from_the_sun, show_4_above_the_clouds, show_5_far_shower,
show_6_storm, show_7_rain_at_sunset, show_8_rainbow, show_9_snow. The points
of the critic side by side: final_points_1, final_points_2, final_lilac.

To see it in the game, once it is built: `time set 12100` for a sunset. `time
set 9300`, then `weather showers 1200`: it showers for a minute, and in the
two minutes after that a rainbow stands in the east. `weather rain` lets it
rain where you stand, `weather thunder` brings a storm.

## 2. The twilight

### 2.1 The course over a day

Everything goes by `down`, the ticks since the sun went under, or in the
morning those until it comes up. The part of a tick is added to `time`.

    time under 6,000:   down = -time
    time under 18,000:  down = time - 12,000
    else:               down = 24,000 - time

The look runs from down -730 to 2,192: ticks 11,270 to 14,192 (L205, L6026)
and 21,808 to 730 (L6026; L205 ends the morning at 24,071, and today's glow
ends at 600).

    down   evening  morning  sun    what one sees
    -730   11,270      730   +7.8   nothing yet
    -400   11,600      400   +4.2   first gold, rims of the clouds light up
     -50   11,950       50   +0.6   gold about the sun, rose opposite it
     300   12,300   23,700   -3.1   the height of it, lit from below
     700   12,700   23,300   -7.5   red and rose, the east is dark already
    1150   13,150   22,850  -12.8   embers at the horizon, ash clouds, stars
    1650   13,650   22,350  -19.3   a last dull red
    2192   14,192   21,808  -26.8   the night of today

    level = smoothstep(-730, -330, down) * (1 - smoothstep(1500, 2192, down))
            * (1 - closed)

`closed` is how far the clouds have shut the sky (3.3), not the rain level.
So a sunset of showers keeps its colours, and a shut sky has none at all.

Values between these frames, straight lines, held past the ends:

    under   -730: 0      -350: 0.35   0: 0.8     300: 1
    top     -400: 1      0: 0.75      300: 0.3   800: 0.1
    graze   -200: 1      700: 0.45
    front   0: -2.2      400: -1.2    900: 0.2   1500: 1.6
    glow    -730: 0      -400: 0.45   -50: 0.8   300: 1      1300: 0.4
    shafts  -730: 0      -300: 1      300: 1     900: 0
    warm    -730: 0      -250: 0.45   150: 0.4   800: 0
    sun picture times    -730: FFFFFF  -340: FFF8E2  50: FFE6B4

### 2.2 Which evening a day has

    days   = day + 1 if time >= 18,000 else day
    number = 2 * days + (0 in the morning, 1 in the evening)
    dice   = mix64(mix64(seed ^ 0x5457494C49474854) + number)   (wrapping)
    first  = dice % 3                    fiery 0, pastel 1, amber 2
    second = (first + 1 + (dice >> 8) % 2) % 3
    part   = (dice >> 16 & 0xFFFF) / 65535
    tilt   = (dice >> 32 & 0xFFFF) / 65535 * 2 - 1
    evening: 1 - 0.40 * part of first, 0.40 * part of second
    morning: 1 - 0.40 * part of DAWN,  0.40 * part of first
    green of every colour times 1 - 0.015 + 0.04 * tilt, at most 255

A morning begins on one day and ends on the next, so before tick 0 the next
day counts. All of it is worked out once a frame on the processor. The clouds
of the hour have their say through the shafts and the shade.

Reference, seed 2026, evenings of days 0 to 4: shares of fiery, pastel and
amber 0/0.8173/0.1827, 0.9429/0/0.0571, 0.7028/0/0.2972, 0.6338/0.3662/0,
0/0.0044/0.9956; tilts 0.9161, 0.6621, 0.0067, 0.9108, -0.1351.

### 2.3 The colours

The owner (28 December 2026), who had seen a sunset of the game of that day: "the
sunset is famously pink and orange and beautiful. This is a video game. You can
withdraw some funds from the "realism"-account and punt it on the "looks cool af"
casino." So FIERY is a neon evening, PASTEL candy, AMBER lava, and DAWN peach, pink
and aqua. Whoever doubts between true and beautiful takes beautiful.

Two lines for each time, `down` first, in this order: zenith, sun_high,
sun_mid, sun_low, far_high, far_mid, far_low, deep, halo, lit_near, lit_far,
ember_near, ember_far, shade_near, shade_far.

FIERY

     -730  6FA8E6 D6D0DA FFDDB0 FFE0A2 9CC0EA D6D1E2 D8D8E6 C6CAD8
           FFE2B2 FFEEC4 FFEFD8 FFD49C FFDEC4 B9AEBA B4BACF
     -400  5F9BEB E9BFD6 FFC79A FFC45C 93B4F0 E6BFE6 D9C0EC C0A8D8
           FFD879 FFE08C FFCFC4 FFAF66 FFAAB4 B58FC4 A79BD6
      -50  4F6FE0 F58BB8 FF9A5C FFA21E 8E86EC F49AD0 C08FE0 A067C0
           FFC23C FFC24A FF9A96 FF7A3C FF6F9A A45CB4 8066CC
      300  4A3FC4 F0489E FF5F5A FF9412 7A4FD0 F45FB4 A056CC 8A3CA4
           FFA91E FFA32E FF6A8C FF4A4A F23C98 8C3CA0 6440B8
      700  2E2496 C02C98 FA3C6C FF7420 5232A8 B83CA4 6E38A8 5C2A80
           FF7A1E FF5C4C D846A0 E82C70 B82C9C 5E2880 422C90
     1150  160F58 6C1C74 D02464 F5501E 281A68 5A2280 361C6C 321650
           FA5A1E C83468 6C2C94 981C6C 6C1C78 3A1A60 261A5C
     1650  090724 220F3C 5E1840 8C2C1C 0E0A30 180E3C 140E38 160C28
           9C341C 501A4C 261848 3C1440 2C1444 1C1038 141038
     2192  04070F 070A14 0B0F18 0C1018 070A14 0B0F18 0C1018 0C1018
           0C1018 0C1018 0C1018 0C1018 0C1018 0A0E16 0A0E16

PASTEL

     -730  78B0EA D4D6E6 FBE2CE FFE8C6 A2C6EC D8D8E8 DCDCEA CDD0DE
           FFF0C8 FFF6E4 FFF6EA FFE6CC FFECDC C4BECC BCC2D6
     -400  62B8F0 F0CCE6 FFD6C4 FFDC9C 96D0F4 F0CCF0 DCCBF4 CBB4E4
           FFE9A8 FFEBC0 FFDDE4 FFC8B0 FFC0D4 C8A4DC B4ACEC
      -50  4CA0EC F8A8DC FFB8B4 FFC878 84B4F4 FAB0E4 CCA8F0 B48CDC
           FFDC80 FFD6A0 FFB4D0 FF9C98 FF8CC4 B47CD4 9488E8
      300  4478E0 F878CC FF8CA8 FFB050 8084EC FC86D4 B880E8 9C60CC
           FFC864 FFBC78 FF8CC0 FF6E90 F85CBC 9C58C8 7460DC
      700  3048B8 C850C4 FC5C9C FF8C54 5C58CC CC5CC8 8054CC 6C409C
           FFA050 FF7C84 E068C4 EC4C98 C448BC 703CA4 4C44B4
     1150  182468 743094 D84488 F8704C 2C2C84 6834A0 402C8C 3C2468
           FC7C4C D45090 7C44B0 A03490 783498 44287C 2C2878
     1650  0A0E2C 26164C 642458 944440 10123C 1C1A4C 181A48 1A1234
           A44C3C 5C2C64 2C245C 442050 342058 20184A 18184C
     2192  04070F 070A14 0B0F18 0C1018 070A14 0B0F18 0C1018 0C1018
           0C1018 0C1018 0C1018 0C1018 0C1018 0A0E16 0A0E16

AMBER

     -730  78B0E8 DAD8DA FFEAC6 FFE9B6 A4C6EC DADEE4 DCDEE6 CCD1DA
           FFE9C0 FFF4D2 FFF4E0 FFE4B4 FFEAD0 BEB8C0 B8C0D2
     -400  6AA8E8 F0CDBC FFD28C FFCB4C 98BEEC F0CCCC DCC4DC C4ACC4
           FFDC70 FFE488 FFD8B0 FFB860 FFB49C BC98B0 AC9CC8
      -50  5480D8 F8A884 FFAE48 FFA814 8C94DC F8AC9C C498C4 A870A0
           FFC830 FFCC44 FFAC74 FF8C2C FF8868 AC6494 8870B8
      300  4850B4 F46A5C FF7A28 FFA00A 7858B8 F8787C A85CA4 903C78
           FFB418 FFB01E FF7C50 FF5A1E F84860 943C78 6C489C
      700  302C88 C83C60 FF5428 FF8210 543890 C04878 743880 602858
           FF8810 FF7424 E04C64 F03C2C C43064 682860 483078
     1150  161450 701C54 D83428 FA5E10 281C5C 5C2464 381E58 34163C
           FC6410 D04430 742C70 A0242C 701C54 3C184C 281C50
     1650  090820 240E2C 641C20 96340C 0E0C2C 1A1034 160E30 180A20
           A43C10 541C2C 281840 40141C 301430 1E0E2C 14102E
     2192  04070F 070A14 0B0F18 0C1018 070A14 0B0F18 0C1018 0C1018
           0C1018 0C1018 0C1018 0C1018 0C1018 0A0E16 0A0E16

DAWN

     -730  74B0EE CCD9E8 FBECD2 FFEFC6 A0C8F0 D2DEEC DAE0EC CDD5E0
           FFF0D2 FFF9E6 FFFAEE FFECC8 FFF2DA BFC4D4 B8C6DA
     -400  5CBCF4 D8DCF0 FFE4C0 FFE89C 8CD4F8 E4D8F4 D4DCF8 C4CCEC
           FFEFA8 FFF4C8 FFF0E0 FFDCA8 FFDCD0 BCB8E4 ACC0F0
      -50  48ACF4 E8C0E4 FFD09C FFD45C 78C4FC F4C0E4 BCB8F4 B0A4E0
           FFE270 FFE898 FFD0C4 FFB878 FFB0BC B094D8 94A4EC
      300  3C90EC E898D0 FFA884 FFBE3C 6CA0F8 F89CD4 A098EC 9880D0
           FFD04C FFCC6C FFA8B0 FF8C64 FC80B0 9470CC 7C84E8
      700  2C5CCC A870C8 FF7C80 FFA03C 4C70DC C078CC 7470DC 6854B4
           FFB03C FF9C74 E488BC F06C84 D860B4 6450B4 4C5CD0
     1150  163080 5C3C9C CC5884 FF8440 284094 6048AC 384498 3C3478
           FF8C3C D06C94 7C58B8 A04C94 7C48A4 403C8C 2C4498
     1650  08143C 1E1E58 5C2C60 94503C 0E1C50 1C2460 18245C 181C44
           A05834 5C386C 2C3070 442C60 342C68 202458 162458
     2192  04070F 070A14 0B0F18 0C1018 070A14 0B0F18 0C1018 0C1018
           0C1018 0C1018 0C1018 0C1018 0C1018 0A0E16 0A0E16

Reference, seed 2026, day 1, tick 12,300: level 1, zenith 73.89 64.71 195.09,
sun_mid 255.00 97.65 87.14, lit_near 255.00 165.62 45.09, shade_far
100.46 65.20 182.40, under 1, top 0.3, graze 0.6944, front -1.45, warm 0.3077.

### 2.4 The open sky, the sun and the stars

`twilight_sky` (section 9) lays it over the sky of today by `level`. The
colours are mixed as light: each is multiplied by itself before, and the root
is taken at the end, so orange and blue meet in rose and not in grey. A 4 by
4 pattern hides the steps of bytes in the dark hours. Reference, the same
evening, bytes at (-0.8, 0.6, 0) (0.8, 0.6, 0) (-0.995, 0.1, 0) (0, 0.05, 1)
(0.6, -0.8, 0), each made one long: 130.02 70.67 185.40; 110.22 71.39 195.71;
245.79 153.25 76.64; 203.16 96.27 167.42; 139.51 61.71 162.53.

The picture of the sun (`low_sun`) gets a hot body of FFFAE4 where its texels
are bright in blue, and its rim goes toward the glow about it, or on a pale
evening one would see an empty orange frame. Sun and moon are seen down to
where the land ends, and it is the land or the sea that hides them (R707, the
owner on 28 December: "the sun seems to be getting cut off in a wrong weird
way"). That rule has taken the place of the first plan, in which the sun
dissolved over the 2 degrees under the horizon, as the drawing tool still has
it. While its middle goes from 9 to 13 degrees under the horizon, the sun of
an evening goes as a whole, over the horizon as under it, or a faint square
of its glow would stand in the last red (R712). Without a pack the built-in
disc takes the warm tint alone. A star keeps `star_left`: little
beside the sunset, so stars come out opposite the sun first, and none low
over the horizon while it rains (3.3).

### 2.5 The clouds

Each cloud that a ray meets asks the map in three places toward the sun, 2, 5
and 11 cells on, how much cloud is in the way of the light:

    y        = height over 192 where the ray came in; for a top its height,
               for an underside 0
    cover    = max(ahead - y, 0) for the three places
    through  = 2 ^ -(cover . (0.16, 0.11, 0.07) * graze)
    slope    = rise - ahead(2 cells)
    soft     = clamp(top + 0.075 slope, 0.12, 1)
    near     = 0.75 for a top, 0.40 for a side
    reach    = for an underside `under`, else mix(by the face, soft,
               near + (1 - near) smoothstep(24, 200, distance))
    by the face: `top`; a side toward the sun 1, across 0.7, away 0.45
    still    = smoothstep(front - 0.9, front + 0.9, dir.x * side of the sun)
    lit      = through * reach * still
    colour   = mix(mix(shade, ember, lit), mix(ember, full, lit), lit)

Two things in it are new since the first design. The heights are the TRUE
ones: a tower of 96 blocks is lit as one, and only today's own tone and the
darkness of a thick cloud count no more than 20 blocks. And the `slope`
stands in for the single step: from above, steps lit red with violet tops
were a wire grid close by and pink noise far away, with one ray a pixel. Now
a far cloud has a lit and a dark side. It costs no read more, since the first
of the three is there anyway.

Thin cloud before the sun glows (`rim`), and the haze takes the light by its
direction (`cloud_mist`). The flat patches of Fast take the mean of
`lit_near` and `lit_far` by the level, mixed under rain as in 3.2.

### 2.6 The shafts of light

From the place of a pixel to the sun twelve places of the sky are asked
whether cloud is there (`shafts`). Many clouds leave a shaft of shade. They
lie over the open sky alone, behind the clouds, near the sun, for an eye
under the clouds. Land that melts into the fog shows them as far as it has
melted (R714), or a far hill that has gone into the fog would stand before
them as a ghost. Nobody has seen them move yet: look at that before anything
is changed.

### 2.7 Fog, air and water

The fog goes to the very colour of the sky behind each place (`fog_behind`),
so no ring stands around the land, and a thin violet air lies before far land
(`evening_fog`). New chunks appear out of the same colour, or they would
flash up pale. Clouds and rain behind land that has gone into the fog are
seen through it, as in the dream (R617): `CloudRays::melting` gets the ramp
of the fog whenever there is a twilight or gathered clouds. By day such land
hides them. So that nothing jumps when an evening begins, the land opens as
far as there is a twilight, or as the clouds have gathered
(`SkyMood::seen_through`, R718). The drawing tool opens it all at once.

The upper face of water shows the sky (`water_face`): that of the evening, or
under a shut sky the grey of the rain, for a royal blue lake under lead grey
breaks the picture as much as one under orange. The game's water is
see-through, so its alpha goes toward 1 by the same share.

Air and water ask for the light of the sky at their place, the level that
every vertex has already, over 15. A pool in a cave, a well or a dark hall
stays as it is.

### 2.8 The light on the land

On the processor, between `Clock::light_tint` and the light map: the mean of
`lit_near` and `lit_far`, scaled so that its strongest channel is that of
today's tint, is mixed in by `warm * level`. The strongest channel and the
factor stay, so nobody sees less and no rule about light changes. For that
the mix is made as strong again as the tint was (R713). The drawing tool
leaves that step out, and its evening land is up to a tenth darker in the
same hue: at tick 12,300 of day 4, seed 3, the light under the open sky is
204 169 202 in the game and 184 153 183 in the tool.

### 2.9 Where there is none

In the dream, the End and the Nether, in a fluid or powder snow, under
Blindness, and on the title screen `TwilightTones` is None. So is it outside
of the hours above, and then nothing of this is called.

## 3. The weather

### 3.1 The idea in numbers

A cell of the cloud map has two bytes now: its strength, as today, and how
READY it is to rain (5.1). One number for the whole world, `cover`, says how
much of the land is under rain clouds, and one, `gather`, how far the clouds
have gathered. Everything follows from how deep in a shower a place is:

    reach = min(cover, 1.5) * eased(gather)      eased(t) = t t (3 - 2 t)
    depth = ready / 255 - (1 - reach)            over 0: inside a shower
    young = min(4 gather, 1)
    swell = young * smoothstep(-0.14, 0.02, depth)
    full  = 0.10 + 0.35 min(reach, 1)
    core  = smoothstep(0.02, full, depth)        1 in the middle of it
    fall  = rain level * core                    how hard it rains there

### 3.2 The clouds

    strength = -0.7 + 1.7 / 255 * byte                       (as today)
    s        = strength + 0.75 swell
    high     = s > 0 ? max(round(20 sqrt(s)), 3) : 0
    tall     = mix(2.2, 3.8, tower) * smoothstep(0, 1, swell)
               * smoothstep(-0.45, 0.20, strength) * core
    rise     = max(min(round(high * (1 + tall)), 96), today's rise)

With no weather `swell` is 0 and the rise is today's table, untouched. The
weakest cell has the strength -0.7 and the lift is 0.75, so there is cloud
over every cell on which rain falls. The towers stand where the highest
cumulus of the clear sky stand. Both bytes only ever raise a cloud, so the
largest of each over a lump of 8 by 8 cells bound the lump. The layer reaches
96 blocks up while anything is gathered, and `MOST_STEPS` goes from 256 to
320: the longest of a million flat rays took 263. One sees 32 blocks inside
of a gathered cloud instead of 8, for the sake of houses on mountains.

The light under them (`under_rain`):

    thick = smoothstep(-0.6, 0.55, strength)
    under = mix(0.66, 0.36, thick) * mix(1, 0.62, tower * swell)
    way   = smoothstep(-4, 34, height over 192)
    left  = `under` for an underside; mix(1.15 under, 1, way) for a side;
            mix(0.93, 1, way) for a top
    k     = mix(1, left, swell * mix(0.45, 1, gather))

By day the tone of today is multiplied by k, and a little cooler. In the
evening the colour goes toward the violet SHADE of the cloud and not toward
black, mixed as light, or gold times grey becomes the brown of a sandstorm:

    dusk = light_mix(shade * mix(0.35, 1, k), dusk, k k)

The haze hides 0.22 * swell of the sky more, in place of today's 0.80 and
0.92, and its colour goes to 0.62 (0.38 in a storm, 0.9 from above).

### 3.3 The sky and the light

    closed = gather * smoothstep(0.45, 1.0, cover)
    storm  = tower * closed

These two go into the functions of today where the rain and the thunder level
went: `rain_sky(colour, closed, storm)` and `SkyTones::of(clock, closed,
..)`. So the greys of L246 come by how far the sky is really shut: between
two showers it is blue, and in steady rain it is as grey as today. Sun, moon
and stars go by `1 - closed`, and today's glow on the clouds too. Stars show
in the high gaps of a night of showers (a departure from L246 and L316), but
none in the curtains: under 7 degrees they are gone by the rain level, over
27 degrees all are left.

The land has two lights and each place takes from both by the swell of the
clouds over it, `swell(depth - 0.02)`:

- the wet one is that of today, `weathered_light(clear, gather, tower)`;
- the dry one is `weathered_light(clear, tower, 0)`: that of a clear day
  while it showers, and in a full storm no brighter than today's rain. So
  nobody stands in bright sunshine in a thunderstorm while the world counts
  the hour as dark.

`weathered_light` blends the tint toward the night's lilac 7A7AFF (L246). On
white snow that turns the ground lavender, today already, and falling snow
would now show it in every cold land. So the weather leaves 0.65 of the lilac
out, with the same strongest channel, which keeps the brightness and all
rules of light. The constant is LESS_LILAC; 0 is the document as it is. The
choice is the lead's or the owner's: out/final_lilac.png shows four steps.

### 3.4 The falling rain far away

A pass of its own, `shaders/rain.wgsl`, one triangle over the frame, only
while it rains or a last thin rain hangs in the air (4). `rain_met` asks the
map on 24 rings about the eye, at 2000 (k / 24)^1.5 blocks, the same for
every slope, so a curtain hangs straight. On each ring:

    fall * mix(0.45, 2.1, smoothstep(-0.45, 0.35, strength)) * far share

so more rain falls out of the thick clouds of the map. Between two rings the
rain goes evenly from one to the other. It is dense: one over 105 blocks in a
shower, 270 under a shut sky, 220 in a storm; thinner about the eye, or one
would see nothing inside of a shower. The sun is asked for on every second
ring (`sun_on`). In a cave only what is far away is seen, by the openness of
the sky over the eye, as with the clouds.

Four rules that are easy to miss:

1. Rain ends at the level of the sea, y 63. The water writes no depth, so a
   flat ray goes on to the bottom of the lake, and rain beyond it would be
   painted onto the water. A ray that is still over 63 where the land ends,
   at the render distance, may go on down to y 0; there is no water any more,
   and without that the foot of a far veil hangs over the hills.
2. Land that has gone into the fog shows the rain behind it. `part` is the
   share of the distance fog: the pass gives mix(rain up to the land, rain up
   to the open sky, part). The second walk is needed only for 0 < part < 1.
3. From over the clouds a veil past 0.7 of the render distance dissolves
   between y 150 and 50, since there is no land for it to stand on, and far
   ones go by up to 0.55 toward the horizon behind them.
4. The colours of a shut sky are those of the day also in the evening, since
   the level of the twilight goes by `1 - closed`.

The colour is `day_veil`, a greyer and darker horizon that is paler where the
sun reaches it, and `dusk_veil`, mixed by the level. The one of the evening
is made of the colours of the clouds and mixed as light: its shade is that of
the clouds with 0.35 of the horizon, its light is `lit_far` to `lit_near`,
toward the sun with 0.45 of `sun_mid` and the glow about it. So the curtains
are gold toward the sun and rose opposite of it. `curtains` hangs folds into
it, bound to the compass and not to the screen.

Snow is the same with a paler shade and no folds. Over dry land the veil ends
between y 180 and 118. What falls where is a table of 64 by 64 chunks about
the eye, two values: dry (0 or 1), and the height from which it snows, `80 +
(temperature - 0.15) / 0.00125` (L250). It is filled when a chunk comes in or
the eye changes its chunk; past the loaded land the nearest known chunk
counts, so a far veil may change its kind as one comes nearer.

### 3.5 Drops, splashes and flakes about the eye

Quads, not the full-screen pass: they touch some percent of the pixels, are
hidden by the depth test for nothing, and one flies through them.
`shaders/drops.wgsl` has no vertex buffer, `draw(0..6, 0..count)`; the place
of drop i is a formula (`_falling` and `_splashes` in sky_drops.py):

    rest  = (dice(i) * box + speed * pace * seconds) wrapped about the eye
    box   = 36 by 24 by 36 blocks, 9,000 drops or 7,000 flakes
    pace  = 0.85 to 1.15 by a second dice
    rain falls 11 blocks a second and leans 0.28; snow 1.5 and sways 0.35
    a drop is there when dice < (0.2 + 0.8 fall) * mix(0.65, 1, tower), the
    column under it is lower, y < 216, and its kind is that of the place
    the quad runs from its place back along (speed - speed of the eye)
    * 0.045 s, at most 1.6 blocks, 0.017 wide; a flake is a square of 0.045
    to 0.085; both fade in from 1.2 to 3.5 blocks and out from 9 to 18

Splashes: 900 small crowns of three strokes, 0.28 seconds each, on random
columns within 14 blocks, on ground, leaves and water. Rain stops at roofs
and leaves by one small table: 48 by 48 columns about the eye with
`height(MotionBlocking)` and the kind of what falls there, `Rg16Sint`, filled
once a tick while it rains. Colour of a drop: 0.9 of the horizon ahead, in
the evening with 0.35 of the light of the clouds, and 0.25 of the light of
the place. The processor runs the same formula and draws lines and squares
with its depth test.

### 3.6 Lightning and thunder

Strikes stay what they are (L260 to L264). What is seen changes: `LIFE_TICKS`
of `LightningBolt` goes from 2 to 10 (fire and damage come with the first
tick as before), and the bolt is drawn as light, `bolt_of` in weather.py:
five halvings with a sideways share of 0.17, a branch at 42 percent of the
pieces of the first four, from y 196 to the ground, in the `GlowBatch` that
is there, in three widths (0.5, 2.2 and 9 blocks at 1.0, 0.35 and 0.10).

Lightning inside of clouds needs no rule and no state. The map is cut into
squares of 512 blocks and the time into beats of 50 ticks; the hash of square
and beat gives the square a flash in 6 percent of the beats, at a place and a
moment of its own, when the depth there is over 0.10 and `tower` over 0.5.
That is about one flash in four seconds in view. The brightness over the
ticks of a flash: 1.0, 0.35, 0.85, 0.5, 0.3, 0.18, 0.1, 0.05. The two
strongest of a frame go into the uniform. They light the faces of the clouds
over 130 blocks, rain over 200, and the light of the sky on the land rises by
up to 0.30 within some 500 blocks.

Thunder comes `distance / 17.15` ticks later: 343 metres a second. The
session keeps a short list of what is on its way. Clear weather, the End and
the dream have none.

### 3.7 Sounds

The files are there (`textures/sounds/ambient/weather`: rain1 to rain8 of 2
seconds, thunder1 to thunder3 of 7 to 8; `random/explode1` to 4).

| New `Sound`        | Event in the table            | Volume, reach    |
|--------------------|-------------------------------|------------------|
| `Rain`             | weather.rain                  | 0.2, the table's |
| `RainAbove`        | weather.rain.above            | 0.1, the table's |
| `Thunder`          | entity.lightning_bolt.thunder | 100, own: 1,600  |
| `LightningStrikes` | entity.lightning_bolt.impact  | 2.0, the table's |

- `Rain`: every 4 ticks a voice at the top of a random wet column within 8
  blocks, 3 in a storm, left out by `1 - fall`. Ten overlap at once, of the
  32 there may be. No loop, so no seam is heard, and one hears on which side
  it rains (L6350 speaks of a loop; voices that overlap are heard as one).
- `RainAbove`: in its place under a roof: the same file, half as loud and at
  pitch 0.7, which is the duller sound.
- `Thunder`: after a strike at pitch 0.8 to 1.0, after a flash in a cloud at
  0.6 to 0.75. The table has 10,000, which would never fade.
- Snow is silent.

The new ones go right before `DragonGrowl`, since a test holds the last
places. `Sound::COUNT` was 79 in W/dr on 28 December and grows by 4. New
`SoundGroup::Weather` (key `weather`, label "Weather", L5750, L6251): `COUNT`
7 to 8. The clips take some 7 MB decoded and are readied when the clouds
begin to gather (`Audio::ready_weather`, as `ready_fight`).

## 4. The rainbows

By plain optics the bow stands where the angle to the point opposite the sun
is about 42 degrees. `along = -dot(dir, sun)` is the cosine of that angle.

    first bow    red 42.4, violet 40.5 by optics; drawn 42.9 to 39.7
    second bow   red 50.4, violet 53.7 by optics; drawn 49.7 to 54.3

They are drawn a little wider (APPROX), since the sun smears them by half a
degree and on a wide view the true band is only a dozen pixels. Red is
outside in the first and inside in the second. Inside the first the sky is
lighter, between the two it is a little darker. How strong it is
(`bow_share`):

    water = (1 - exp(-thick * liquid)) * sunlit      sunlit drops, no snow
    share = min(water * (1 - closed) / 0.30, 1)
            * smoothstep(sin -1, sin 1.5, sun.y)     no sun, no bow
            * mix(0.10, 1, smoothstep(60, 450, distance of the land))
    out   = behind * (1 - hide * share) + light * sunlight * share

So no bow stands under a shut sky, and none lies like a sticker over the
grass at one's feet: before near land it fades. `sunlight` is FFFAEE by day
and goes by the level to `lit_near` times itself, so the bow of the last
minutes is red, gold and green, with no blue.

Where it is hidden follows by itself: no rain, no bow; land ends the way
through the rain; with the sun over 42 degrees the ring lies under the
horizon and only a flyer with rain under him sees it. From over the clouds
they hide it, since the pass comes before theirs.

THE LAST THIN RAIN. A bow is strongest just after a shower. While the clouds
break up, a last thin rain hangs in the air for it, in the picture alone: it
is not drawn as a veil and wets nothing.

    trace = raining ? 0
          : 0.6 * min(3 (gather - coming), 1) * (1 - rain level)
    thin  = max(fall, trace * core at the depth ready - (1 - 1.2))

It comes over the 5 seconds in which the rain fades and is gone with the
clouds, three minutes later. And every rain ends in showers (5.2), so that
there is sun for it.

HOW OFTEN. bow_often.py plays 140 rains of the lengths of L236 with all of
this and asks every 12 seconds how much of the arch over the horizon is
clear. 84 to 90 of 100 rains have a time with HALF AN ARCH OR MORE, 1.6
minutes in such a rain, 0.6 to 0.9 of them after the rain. That is one such
rain in about 1.8 hours of play, and some 50 seconds in an hour (the first
design had 20). Some piece of a bow stands in 91 of 100 rains, for 2.6
minutes. Not counted: hills before it, a player who looks the other way, and
who sleeps ends the rain. After `time set 9300` and `weather showers 1200`
all of 60 places that were tried got half an arch or more.

## 5. The rules of the world and the saves

The documents already make the difference that is needed. They call "it is
raining" a state of the world (L228 to L242), and they say of a spot "if it
is raining there" (L254), "a spot that is rained on" (L256), "only valid if
it is actually raining at that position" (L262). So:

- The STATE stays one for the whole world: the flags, the countdowns, their
  lengths, the fades, sleeping, the sky light level of the rules (3 darker in
  rain, 5 in thunder), monsters, daylight detectors, villagers who seek
  shelter. Nothing in L228 to L245 changes.
- What FALLS is local: `World::is_raining_at` and snowfall ask for the clouds
  over the place too. Fire, farmland, burning creatures, the burning player
  and lightning follow by themselves, since all of them ask that function.

In play, over 300 rains at one place each: 297 wet the place. It gets rain
for 68 percent of the time of a rain, in 1.8 showers of 4.8 minutes (median;
counted before every rain ended in showers, which takes a little off).

### 5.1 How ready a cell is

    clouds = Rng(mix64(seed ^ CLOUD_SALT))         the stream of the CloudMap
    wide   = RingNoise(clouds, 8)                  its very first noise
    own    = Rng(mix64(seed ^ SHOWER_SALT))
    broad, fine, ragged = RingNoise(own, 7), (own, 26), (own, 61)

    ready(ix, iz) -> u8, for a cell of 4 blocks of the map, wrapped by 1,024:
      x = (ix + 0.5) / 1024, z = (iz + 0.5) / 1024
      n = broad + 0.7 wide + 0.2 fine + 0.16 ragged
      round(255 * smoothstep(-0.46, 0.46, n))

Showers grow out of the groups in which the clouds lie. The world works a
cell out where it is asked (four samples) and never knows the cloud map; the
map writes the same numbers into a table for the picture, equal in 60,000 of
60,000 cells. Reference bytes at the cells (0,0) (1,0) (0,1) (100,200)
(511,37) (1023,1023) (-1,5): seed 2026: 124 118 122 0 20 131 127; seed 1: 132
137 136 7 8 123 150; seed -7: 125 123 122 138 81 130 108.

### 5.2 How much of the land is wet

    cover_at(seed, time):
      beat = time / 6,000, k = floor(beat)
      u(k) = mix64((seed ^ COVER_SALT) + k) / 2^64            (wrapping)
      0.25 + 0.90 * mix(u(k), u(k + 1), eased(beat - k))
    own = asked > 0 ? asked : cover_at + 0.40 * tower

    goal while it rains:
      asked >= 1.15 or the weather rule off:  own
      else mix(own, 0.35, eased(1 - rain_time / 2,400)) in the last 2,400
    goal else: mix(0.35, own, min(coming / gather, 1)), or own if gather = 0

    each tick: cover = goal while gather = 0, else toward it by 0.004 at most

So one rain has showers and stretches of steady rain, and EVERY rain ends in
showers: what then breaks up is a sky of showers with sun between them. A
storm covers 0.65 of the land at the least, so there are few sunny gaps in
it. Reference, seed 2026 at the times 0, 3,000, 6,000, 28,800, 100,000:
0.584977 0.546079 0.507181 1.083308 0.879452.

### 5.3 The levels

Beside the two that there are, moved in `fade`, which runs every tick:

    ramp(left, lead) = 1 - left / lead when 0 < left <= lead, else 0
    coming = raining ? 1
           : the weather rule is off or clear_time > 0 ? 0
           : ramp(rain_time, 2,400)
    gather = raining ? min(gather + 0.01, 1)
           : max(gather - down, coming)
    stormy = thundering ? coming : min(coming, ramp(thunder_time, 2,400))
    tower  = raining and thundering ? min(tower + 0.01, 1)
           : max(tower - down, stormy)
    down   = clear_time > 0 ? 0.01 : 1 / 3,600

The clouds gather in the two minutes before a rain and break up in the three
minutes after it. `gather` is never under the rain level and `tower` never
under the thunder, so rain never falls out of a small white cloud. With the
weather rule off the countdown stands still, so nothing gathers for a rain
that never comes, and what had gathered goes (checked: gather 0.5, rule off,
0 after 5,000 ticks). No level moves by more than 0.01 a tick, and the wet
share of the land by no more than 0.0006 in the course of the weather.

### 5.4 Rain at a place

    rain_depth(x, y, z) -> f64:
      drop  = 0.28 * min(y - 192, 0)
      east  = x - 0.048 * game_time + way.0 * drop
      south = z - 0.014 * game_time + way.1 * drop
      ready(floor(east / 4), floor(south / 4)) / 255 - (1 - min(cover, 1.5))
      with way = (0.96, 0.28), the wind (0.048, 0.014) made one long
    falls_at(pos)      = has_weather && raining && y < 216
                         && rain_depth(middle of pos) > 0.02
    is_raining_at(pos) = falls_at && can_see_sky && precipitation == Rain

The flag is asked first, so a clear day costs nothing. For the five seconds
in which a command has the sky gather, rain wets a little ahead of its
picture. Over y 216 nothing falls: rain clouds are thicker than that, and one
is over the rain there. High peaks gain no layers of snow; FALL_TOP is one
constant.

### 5.5 Who asks for the weather

| Place                                  | With this design             |
|----------------------------------------|------------------------------|
| `World::is_raining_at`                 | local, 5.4                   |
| `fire_spread.rs`, three places (L2024) | the same call, local by it   |
| `random_ticks.rs` farmland (L1607)     | the same                     |
| `mob.rs` `tick_fire` (L2058)           | the same                     |
| `player.rs` `puts_out_burning`         | the same                     |
| `on_lightning_candidate` (L262)        | the same: no bolt out of blue|
| `weather_effects.rs` `snow` (L254)     | `falls_at` for the flag      |
| `weather_effects.rs` `freeze` (L253)   | unchanged, regardless of rain|
| `chunk_weather`, the roll for lightning| unchanged, same dice order   |
| `sky_level` (L245), sleeping, monsters,| unchanged, the whole world   |
| detectors, `sign_face.rs`, dreaming    |                              |
| `village_shelter.rs` `is_stormy`       | unchanged                    |
| `World::skip_night` (L241, L277)       | unchanged; then they break up|
| `natural_spawner.rs` `monster_light`   | an error of today, 8.9       |
| `command.rs` `weather`                 | 5.6                          |
| `banner_draw.rs` `wind_at`             | 1 + swell at the banner      |

The critic compared this with the code and found no asker missing. There are
no bees, conduits, riptide, channelling and no filling of cauldrons in the
game; when they come, they ask `is_raining_at`.

### 5.6 The command

    weather rain [ticks]      asked = clamp(1 - ready + 0.20, 0.35, 1.10)
    weather thunder [ticks]   the same with 0.65 as the least
    weather showers [ticks]   new word: rain with asked = 0.35
    weather clear [ticks]     as today; the sky clears in five seconds

`ready` is that of the place of the player over 255 at that moment. So it
rains hard where he stands, and the sky is open where the map allows it. A
closed sheet over everything would be the weakest picture, in which neither a
sunset nor a rainbow can ever come. `Weather::set`, which the tests use, asks
for 1.15: rain everywhere, at once and to its end, as before.

### 5.7 Saves, and worlds of today

The 14 bytes of `Weather` stay as they are. `gather`, `tower` and `cover` are
worked out when a world is read (`Weather::settle`): 1 when it rains or
storms, else the ramps above, and the goal of 5.2. `asked` goes into
`LevelData` behind a tag of its own, the next free one (0xCD in W/dr), and
only when it is not 0, so every other world keeps its bytes.

A world of today that is opened in the middle of rain keeps the flag and the
rest of its time; the clouds stand gathered at once, and what was a closed
grey sheet may now be a shower ahead and sun overhead. No block changes at
that moment. Farmland that is dry then loses one step of moisture at a random
tick as always and gets 7 back with the next shower. Snow that lies stays. A
world opened within three minutes after a rain has clouds that have broken up
already; that is all that is lost.

## 6. The cost

Counted in the tool at the owner's 109.6 degrees and 24 chunks, seed 2, mean
of three ways to look: reads of a table a pixel. "Walk" is the walk through
the clouds, which is there today; "light" the light on the clouds and the
shafts; "rain" the veils with their sun.

| Sky and height of the eye | Walk | Light | Rain | All  |
|---------------------------|------|-------|------|------|
| clear day, y 75           |  2.5 |  0    |  0   |  2.5 |
| clear day, y 200          |  5.8 |  0    |  0   |  5.8 |
| clear day, y 240          |  4.7 |  0    |  0   |  4.7 |
| clear dusk, y 75          |  2.5 |  1.7  |  0   |  4.3 |
| clear dusk, y 200         |  5.9 |  3.5  |  0   |  9.4 |
| clear dusk, y 240         |  5.0 |  0.8  |  0   |  5.8 |
| showers at dusk, y 75     |  4.6 |  2.0  |  9.3 | 15.9 |
| showers at dusk, y 200    | 13.8 |  3.8  |  8.3 | 25.9 |
| showers at dusk, y 240    | 14.3 |  1.0  |  6.6 | 22.0 |
| steady rain, y 75         |  1.1 |  0    |  9.3 | 10.4 |
| storm at dusk, y 240      | 18.5 |  2.0  |  6.6 | 27.1 |

- By day and at night with no weather: not one read more, no pass more, one
  compare for a pixel. Only the two tables have two bytes a cell (2.1 MB
  instead of 1.1).
- THE WORST FRAME is a storm at dusk seen from y 240: 27 reads against 4.7 of
  today, at 1920 by 1080 some 56 million a frame. By the reads alone I expect
  under a millisecond on the RTX 5060. That is an estimate, and 8.8 says how
  it is measured and what is taken back if it is wrong.
- Arithmetic, a rough count by hand: sky 110 operations, haze 60, a cloud
  that is met 110, fog 150 for a pixel of land, water one more sky, a ring of
  the rain about 60, a bow 60 within 54.3 degrees of the point opposite the
  sun. Up to 24 rings a ray, 9 on the mean.
- A frame on the processor: four small tables mixed, two uniforms of 336 and
  176 bytes, a sort of some 35 squares for the flashes in a storm. Drops: one
  call, 54,000 vertices, splashes 16,200, no upload.
- Light on the land by its place: while anything is gathered one read a
  vertex and one sample a fragment more.
- A tick: 48 by 48 heights while it rains, and four noise samples for each
  question of `is_raining_at` while the flag is on; with 200 creatures some
  800 samples, by estimate a few hundredths of a millisecond of the 50.
- THE PROCESSOR'S WAY pays for every read itself. By reckoning, not measured:
  at 25 nanoseconds a read with its share of the arithmetic, 27 reads are 0.7
  microseconds a pixel, so 640 by 360 takes 0.16 s on one core and 0.02 s on
  eight, and 1280 by 720 0.08 s on eight, five times what the clouds of today
  take. The tests that hold both ways against each other use frames of 160 by
  90 or less. Unit J writes the measured seconds here.
- MAKING THE MAP of a world: four noises over a million cells more, once. The
  maps are made in the first frame of a world today, which would be a hitch.
  It is a CONDITION of this design that `CloudMap::of` runs in the loading of
  the world, on a thread of its own (unit G).

## 7. The constants

Each stands once in the code: in `sky_constants.rs`, those of 7.1 in
`weather.rs`, `cloud_layer.rs` and `shower_field.rs`. The values here are
written by a script out of the reference, so they are the ones the pictures
were drawn with. Two names in one row are the ends of a ramp, in the order in
which `smoothstep` takes them, but for LOW_START and LOW_END, which run down.
The colours and the times of the twilight are in 2.1 to 2.3, all APPROX; its
first and last tick are those of L205 and L6026.

### 7.1 The world

All APPROX.

| Name                      | Value              | What it is               |
|---------------------------|--------------------|--------------------------|
| SHOWER_SALT               | 0x53484f5745525331 | stream of 5.1            |
| COVER_SALT                | 0x434f564552533031 | stream of 5.2            |
| BROAD, FINE, RAGGED_WAVES | 7, 26, 61          | noises of 5.1            |
| WIDE, FINE, RAGGED_SHARE  | 0.7, 0.2, 0.16     | their shares             |
| EVEN_RAMP                 | -0.46, 0.46        | makes the bytes even     |
| COVER                     | 0.25, 1.15         | least and most of land   |
| COVER_TICKS               | 6,000              | a new number so often    |
| COVER_STORM               | 0.4                | a storm covers more      |
| COVER_END, END_TICKS      | 0.35, 2,400        | rain ends in showers     |
| COVER_STEP                | 0.004              | the most in a tick       |
| GATHER, TOWER_TICKS       | 2,400, 2,400       | before rain and storm    |
| BREAK_TICKS               | 3,600              | after them               |
| FALL_FROM                 | 0.02               | depth where it rains     |
| FALL_FULL                 | 0.1, 0.35          | a + b min(reach, 1)      |
| FALL_TOP                  | 216                | nothing falls over it    |
| LEAN                      | 0.28               | to the side, per block   |
| EVERYWHERE                | 1.15               | what `Weather::set` asks |
| ASK_LEAST, _STORM, _MOST  | 0.35, 0.65, 1.1    | the command              |
| ASK_DEPTH, SHOWERS        | 0.2, 0.35          | the command              |
| TRACE                     | 0.6                | the last thin rain       |

### 7.2 The open sky, fog and water

| Name                   | Value                | Source | What it is       |
|------------------------|----------------------|--------|------------------|
| SUN_LAYERS             | 1/0.26 1/0.1 1/0.034 | APPROX | one over the     |
|                        |                      |        | slopes, by the   |
|                        |                      |        | sun              |
| FAR_LAYERS             | 1/0.34 1/0.17 1/0.05 | APPROX | the same         |
|                        |                      |        | opposite the sun |
| HALO_POWER             | 14                   | APPROX | how narrow the   |
|                        |                      |        | wide glow is     |
| HALO_SHARE             | 0.75                 | APPROX | how strong       |
| GLARE_POWER            | 90                   | APPROX | how narrow the   |
|                        |                      |        | inner glow is    |
| GLARE_SHARE            | 0.6                  | APPROX | how strong       |
| SUN_CORE_START, _END   | 90/255 to 200/255    | APPROX | blue of a texel  |
|                        |                      |        | of the body      |
| SUN_HOT                | FFFAE4               | APPROX | its colour, 0 to |
|                        |                      |        | 1                |
| SUN_RIM                | 0.55                 | APPROX | how much glow    |
|                        |                      |        | the rim takes    |
| STAR_GLOW              | 0.9                  | APPROX | what the glow    |
|                        |                      |        | hides of stars   |
| STAR_SLOPE             | 3                    | APPROX | how fast that    |
|                        |                      |        | ends upward      |
| RAIN_STARS_START, _END | 0.12 to 0.45         | APPROX | no stars under   |
|                        |                      |        | it in rain       |
| AIR_SHARE              | 0.45                 | APPROX | the violet air   |
|                        |                      |        | before land      |
| AIR_START              | 0.1                  | APPROX | share of the     |
|                        |                      |        | render distance  |
| WATER_LEAST            | 0.12                 | APPROX | the sky in       |
|                        |                      |        | water, straight  |
|                        |                      |        | down             |
| WATER_MORE             | 0.68                 | APPROX | what a flat look |
|                        |                      |        | adds             |
| WATER_POWER            | 4                    | APPROX | how fast that    |
|                        |                      |        | comes            |
| WATER_DRAW             | 0.45                 | APPROX | waves draw the   |
|                        |                      |        | sky down         |
| WATER_RAIN             | 0.3                  | APPROX | rain roughens it |
| WATER_GREY             | 0.82                 | APPROX | how dark that    |
|                        |                      |        | grey is          |

### 7.3 The light on the clouds, shafts

| Name              | Value            | Source | What it is                |
|-------------------|------------------|--------|---------------------------|
| AHEAD_1           | 2                | APPROX | cells toward the sun      |
| AHEAD_2           | 5                | APPROX | the same                  |
| AHEAD_3           | 11               | APPROX | the same                  |
| TAKES             | 0.16, 0.11, 0.07 | APPROX | what a block of cloud     |
|                   |                  |        | takes there               |
| SUNWARD_SIDE      | 1                | APPROX | light on a side to the    |
|                   |                  |        | sun                       |
| ACROSS_SIDE       | 0.7              | APPROX | on one across             |
| LEE_SIDE          | 0.45             | APPROX | on one away from it       |
| SLOPE_GAIN        | 0.075            | APPROX | light for a block of fall |
| SLOPE_LEAST       | 0.12             | APPROX | the least of it           |
| SLOPE_TOP         | 0.75             | APPROX | how much a near top has   |
|                   |                  |        | of it                     |
| SLOPE_SIDE        | 0.4              | APPROX | and a near side           |
| SLOPE_START, _END | 24 to 200        | APPROX | blocks to all of it       |
| FRONT_HALF        | 0.9              | APPROX | edge of the coming night  |
| THIN_SHADE        | 1.06             | APPROX | shade of thin cloud       |
| THICK_SHADE       | 0.16             | APPROX | what thick cloud has less |
| RIM_SHARE         | 0.8              | APPROX | thin cloud before the sun |
| RIM_POWER         | 10               | APPROX | how near to the sun       |
| TWILIGHT_RIM      | 4                | APPROX | blocks that halve it      |
| MIST_LIGHT        | 0.7              | APPROX | light in the haze         |
| MIST_GLOW         | 0.5              | APPROX | its glow by the sun       |
| SHAFT_STEPS       | 12               | APPROX | reads for a pixel         |
| SHAFT_SHARE       | 0.62             | APPROX | how strong the shafts are |
| SHAFT_POWER       | 8                | APPROX | how near to the sun       |
| SHAFT_LEAST       | 0.02             | APPROX | the least that is drawn   |
| SHAFT_SUN         | 0.03             | APPROX | the least height of the   |
|                   |                  |        | sun                       |
| SHAFT_REACH       | 0.85             | APPROX | how far toward it         |
| SHAFT_DENSE       | 5                | APPROX | how dark a shut way is    |
| SHAFT_FULL        | 8                | APPROX | blocks of cloud that shut |
|                   |                  |        | it                        |
| SHAFT_FOOT        | 0.03             | APPROX | none under this slope     |
| SHAFT_UNDER       | 24               | APPROX | blocks under y 192        |
| DISC_START, _END  | 0.965 to 0.988   | APPROX | none before the disc      |

### 7.4 The clouds in the weather

| Name               | Value            | Source | What it is               |
|--------------------|------------------|--------|--------------------------|
| SWELL_START, _END  | -0.14 to 0.02    | APPROX | depth at which clouds    |
|                    |                  |        | swell                    |
| SWELL              | 0.75             | APPROX | how much, in strengths   |
| FALL_FROM          | 0.02             | APPROX | depth at which it rains  |
| TALL_RAIN          | 2.2              | APPROX | how much higher in rain  |
| TALL_STORM         | 3.8              | APPROX | and in a storm           |
| TALL_START, _END   | -0.45 to 0.2     | APPROX | strengths that grow      |
| MOST_TALL          | 96               | APPROX | the highest cloud,       |
|                    |                  |        | blocks                   |
| MOST_STEPS         | 320              | APPROX | the most squares of a    |
|                    |                  |        | ray                      |
| INNER_GATHERED     | 32               | APPROX | how far one sees inside  |
| UNDER_THIN         | 0.66             | APPROX | light under thin rain    |
|                    |                  |        | cloud                    |
| UNDER_THICK        | 0.36             | APPROX | and under thick          |
| UNDER_START, _END  | -0.6 to 0.55     | APPROX | strengths of the two     |
| UNDER_STORM        | 0.62             | APPROX | what a storm leaves      |
| UNDER_YOUNG        | 0.45             | APPROX | while they gather        |
| COOL               | 0.94, 0.99, 1.08 | APPROX | the colour of a dark     |
|                    |                  |        | cloud                    |
| SIDE_BLOCKS        | 34               | APPROX | from dark foot to white  |
|                    |                  |        | head                     |
| SHADE_LEAST        | 0.35             | APPROX | shade that stays at dusk |
| RAIN_SHEET         | 0.22             | APPROX | what the haze hides more |
| MIST_RAIN          | 0.62             | APPROX | colour of the haze in    |
|                    |                  |        | rain                     |
| MIST_STORM         | 0.38             | APPROX | and in a storm           |
| CLOSED_START, _END | 0.45 to 1        | APPROX | cover that shuts the sky |
| LESS_LILAC         | 0.65             | APPROX | lilac left out of the    |
|                    |                  |        | tint                     |

### 7.5 The falling rain

| Name                     | Value         | Source    | What it is         |
|--------------------------|---------------|-----------|--------------------|
| RAIN_SHOWER              | 105           | APPROX    | blocks that hide,  |
|                          |               |           | in a shower        |
| RAIN_CLOSED              | 270           | APPROX    | under a shut sky   |
| RAIN_STORM               | 220           | APPROX    | in a storm         |
| RAIN_FLOOR               | 63            | sea level | rain ends at the   |
|                          |               |           | sea                |
| RAIN_DEEP                | 0             | APPROX    | past the last land |
| RAIN_STEPS               | 24            | APPROX    | the rings          |
| RAIN_POWER               | 1.5           | APPROX    | how they spread    |
| SUN_THROUGH              | 0.7           | APPROX    | sun that rain      |
|                          |               |           | takes              |
| SUN_UNDER_LOW, _HIGH     | 0.09 to 0.26  | APPROX    | sun shines in      |
|                          |               |           | under them         |
| LEAN                     | 0.28          | APPROX    | rain leans, a      |
|                          |               |           | block down         |
| FALL_TOP                 | 216           | APPROX    | nothing falls over |
|                          |               |           | it                 |
| RAIN_SHELTER_START, _END | 16 to 200     | APPROX    | seen from a cave   |
| NEAR_RAIN                | 0.4           | APPROX    | rain about the eye |
| NEAR_START, _END         | 60 to 320     | APPROX    | and its reach      |
| OVER_START, _END         | -16 to 24     | APPROX    | eye over 192: from |
|                          |               |           | above              |
| FOOT_START, _END         | 0.7 to 1      | APPROX    | share of the       |
|                          |               |           | render distance    |
| FOOT_LOW, _HIGH          | 50 to 150     | APPROX    | the foot dissolves |
| PALE_SHARE               | 0.55          | APPROX    | far veils from     |
|                          |               |           | above              |
| PALE_START, _END         | 200 to 1,400  | APPROX    | how far            |
| SHAFT_THIN               | 0.45          | APPROX    | rain out of thin   |
|                          |               |           | cloud              |
| SHAFT_THICK              | 2.1           | APPROX    | and out of thick   |
| SHAFT_START, _END        | -0.45 to 0.35 | APPROX    | strengths of the   |
|                          |               |           | two                |
| DRY_LOW, _HIGH           | 118 to 180    | APPROX    | ends in the air    |
| CURTAIN_SHARE            | 0.6           | APPROX    | the folds          |
| CURTAIN_NEAR, _FAR       | 80 to 420     | APPROX    | from how far on    |
| CURTAIN_NEAR_STORM       | 30            | APPROX    | in a storm         |
| CURTAIN_FAR_STORM        | 240           | APPROX    | in a storm         |
| CURTAIN_UP_START, _END   | 0.3 to 0.75   | APPROX    | none overhead      |
| CURTAIN_DOWN_START, _END | -0.2 to -0.04 | APPROX    | none at one's feet |

### 7.6 The colour of the rain, lightning

| Name              | Value                | Source | What it is            |
|-------------------|----------------------|--------|-----------------------|
| VEIL_SHOWER       | 0.6                  | APPROX | shade against the     |
|                   |                      |        | horizon               |
| VEIL_CLOSED       | 0.97                 | APPROX | under a shut sky      |
| VEIL_SUN          | 0.98                 | APPROX | where the sun is on   |
|                   |                      |        | it                    |
| VEIL_TOP          | 0.82                 | APPROX | darker under the      |
|                   |                      |        | cloud                 |
| VEIL_STEEP        | 0.86                 | APPROX | looking up, shut sky  |
| VEIL_STEEP_STORM  | 0.55                 | APPROX | in a storm            |
| VEIL_STORM        | 0.95                 | APPROX | a storm               |
| VEIL_NIGHT        | 1.45                 | APPROX | paler than the night  |
| VEIL_SNOW         | 0.8                  | APPROX | snow                  |
| VEIL_GREY         | 0.45                 | APPROX | how grey              |
| VEIL_GAIN         | 0.3, 0.45, 0.35, 0.3 | APPROX | all, away, toward,    |
|                   |                      |        | low sun               |
| COOL_VEIL         | 0.97, 0.99, 1.04     | APPROX | its colour            |
| LOW_START, _END   | 0.3 to 0.1           | APPROX | which sun is low      |
| DUSK_BEHIND       | 0.35                 | APPROX | horizon in the shade  |
| DUSK_SHADE        | 0.92                 | APPROX | how dark that is      |
| DUSK_MID          | 0.45                 | APPROX | middle of the sky in  |
|                   |                      |        | it                    |
| DUSK_HALO         | 0.7                  | APPROX | the glow in it        |
| DUSK_POWER        | 10                   | APPROX | how near to the sun   |
| DUSK_GAIN         | 0.35, 0.35, 0.5, 0.3 | APPROX | all, toward, away,    |
|                   |                      |        | close                 |
| FLASH_TONE        | E2E8FF               | APPROX | lightning, 0 to 1     |
| FLASH_BLOCKS      | 130                  | APPROX | its reach on clouds   |
| FLASH_RAIN_BLOCKS | 200                  | APPROX | on rain               |
| FLASH_VEIL        | 0.6                  | APPROX | how much of it on     |
|                   |                      |        | rain                  |
| FLASH_LAND        | 0.3                  | APPROX | on the land           |
| FLASH_LAND_BLOCKS | 500                  | APPROX | and its reach there   |

### 7.7 The rainbow

| Name                | Value             | Source      | What it is        |
|---------------------|-------------------|-------------|-------------------|
| FIRST_RED           | cos 42.9          | optics 42.4 | degrees           |
| FIRST_VIOLET        | cos 39.7          | optics 40.5 | degrees           |
| SECOND_RED          | cos 49.7          | optics 50.4 | degrees           |
| SECOND_VIOLET       | cos 54.3          | optics 53.7 | degrees           |
| BOW_PLACE           | 0.74, 0.47, 0.22  | APPROX      | where red, green, |
|                     |                   |             | blue peak         |
| BOW_REACH           | 0.34, 0.3, 0.3    | APPROX      | how far each      |
|                     |                   |             | reaches           |
| VIOLET_RED          | 0.22              | APPROX      | red again in the  |
|                     |                   |             | violet            |
| WHITEN              | 0.16              | APPROX      | what the others   |
|                     |                   |             | get               |
| FIRST_SHARE         | 0.46              | APPROX      | the first bow     |
| SECOND_SHARE        | 0.1               | APPROX      | the second        |
| INNER_SHARE         | 0.13              | APPROX      | the light sky     |
|                     |                   |             | inside            |
| INNER_START, _END   | 0.8 to cos 8      | APPROX      | cosines where it  |
|                     |                   |             | ends              |
| DARK_SHARE          | 0.06              | APPROX      | the dark between  |
| BOW_COVER           | 0.55              | APPROX      | what it hides     |
|                     |                   |             | behind it         |
| FULL_RAIN           | 0.3               | APPROX      | sunlit rain for   |
|                     |                   |             | all of it         |
| BOW_NEAR            | 0.1               | APPROX      | before near land  |
| BOW_START, _END     | 60 to 450         | APPROX      | blocks to all of  |
|                     |                   |             | it                |
| BOW_SUN_START, _END | sin -1 to sin 1.5 | APPROX      | height of the     |
|                     |                   |             | sun, off and on   |
| TRACE_COVER         | 1.2               | APPROX      | land under the    |
|                     |                   |             | last thin rain    |

The angles of the bow are in degrees; colours as RRGGBB. The folds of the
curtains are 0.055, 0.019 and 0.007 radians wide with the shares 0.5, 0.3 and
0.2. The greys and blends of L246 (RAIN_BLEND 0.3125, THUNDER_BLEND
0.52734375, 0.6 and 0.94 for the sky) stay where they are.

### 7.8 Drops, lightning and sounds

All APPROX.

| Name                       | Value               | What it is             |
|----------------------------|---------------------|------------------------|
| BOX                        | 36, 24              | width and height in    |
|                            |                     | blocks                 |
| DROPS, FLAKES, SPLASHES    | 9,000, 7,000, 900   | how many               |
| FAIR_DROPS                 | 0.65                | share of them without  |
|                            |                     | a storm                |
| RAIN_SPEED, SNOW_SPEED     | 11.0, 1.5           | blocks a second        |
| SHUTTER, MOST_STREAK       | 0.045, 1.6          | seconds and blocks of  |
|                            |                     | a streak               |
| DROP_WIDE, FLAKE_WIDE      | 0.017, 0.045, 0.085 | blocks                 |
| DROP_SHARE, FLAKE_SHARE    | 0.42, 0.92          | how thick they are     |
| CLOSE, EDGE                | 1.2, 3.5; 9, 18     | fade in and out        |
| SPLASH_SECONDS, _REACH     | 0.28, 14.0          | life, and blocks from  |
|                            |                     | the eye                |
| LIFE_TICKS of a bolt       | 10                  | 2 today (R96)          |
| FLASH_SQUARE, _BEAT, _ODDS | 512, 50, 0.06       | blocks, ticks, chance  |
| SOUND_SPEED                | 17.15               | blocks a tick; 343     |
|                            |                     | m/s, physics           |


## 8. The building plan

### 8.1 The order

Unit G lays the ground alone. After it the units A to F can be built at the
same time in separate copies: no file is in two of them. Two at a time are
enough for the memory of this computer; the pairs A and C, B1 and D, B2 and
E, then F keep the ones that need the most thought apart. Unit J puts it
together and switches it on. Until J nothing on the screen changes: every
unit works against `SkyMood`, which G fills with "nothing", and tests with
moods of its own.

| Unit | What                                  | Rests on | Size   |
|------|---------------------------------------|----------|--------|
| G    | the ground: types, texts, buffers     | -        | large  |
| A    | the rules of the world, saves, command| G        | middle |
| B1   | the open sky, sun and stars           | G        | small  |
| B2   | the land: fog, air, water, two lights | G        | large  |
| C    | the clouds: heights, light, shafts    | G        | large  |
| D    | the falling rain and the rainbow      | G        | middle |
| E    | drops, splashes, flakes               | G        | middle |
| F    | lightning and sounds                  | G        | middle |
| J    | joining, switching on, measuring      | all      | middle |
| S    | the darkness of the spawner (8.9)     | -        | tiny   |

SHARED FILES. `renderer.rs`, `gpu_world.rs`, `gpu_world_frame.rs`, every
`lib.rs` and `session.rs` belong to G and J alone. G writes all `mod` lines
and all calls into them, so that no other unit has to open one. Who needs a
change there writes it down for J.

Every unit: `#[test]` names begin with the row of the unit in
docs/architecture.md (the next free ones); every shader text is parsed and
validated by naga in a test, as `the_terrain_shader_parses_and_is_valid`
does; every constant comes from `sky_constants.rs` and is written nowhere
else; both ways of drawing take it from there.

### 8.2 G, the ground

Files, new unless marked: core `ring_noise.rs` (moved from render, now
public, unchanged), core `lib.rs`; world `cloud_layer.rs`, `shower_field.rs`,
`sky_levels.rs`, `lib.rs`; render `twilight_keys.rs`, `twilight_tones.rs`,
`sky_constants.rs`, `sky_look.rs`, `shower.rs`, `sky_mood.rs`, `gpu_mood.rs`,
`gpu_cloud_table.rs`, `shaders/twilight.wgsl`, `shaders/shower.wgsl`,
`shaders/cloud_base.wgsl`, stubs of all files of C to F; changed
`gpu_layouts.rs`, `renderer.rs`, `gpu_world.rs`, `gpu_world_frame.rs`,
`cloud_map.rs` (constants move out, the map is made while the world loads),
`gpu_clouds.rs` (its tables come from `GpuCloudTable`); game
`session/weather_voices.rs` (empty) and its call after `tick_weather`; app
`frame_bench_options.rs`, `cli.rs`, `frame_bench.rs`: `--weather
<rain|showers|thunder>`, `--height <y>`, `--fov <degrees>`.

```rust
// haiku_core
impl RingNoise {
  pub fn new(rng: &mut Rng, waves: usize) -> RingNoise;
  pub fn sample(&self, x: f64, z: f64) -> f64;
}

// haiku_world, cloud_layer.rs: what the rule and the picture share.
pub const CLOUD_CELL_BLOCKS: f64 = 4.0;
pub const CLOUD_MAP_CELLS: usize = 1_024;
pub const CLOUD_WIND: (f64, f64) = (0.048, 0.014);
pub const CLOUD_SALT: u64 = 0x434C_4F55_4453_3837;
pub const CLOUD_WIDE_WAVES: usize = 8;

// haiku_world, shower_field.rs (5.1)
#[derive(Clone, Debug, PartialEq)]
pub struct ShowerField { /* four RingNoise */ }
impl ShowerField {
  pub fn of(seed: i64) -> ShowerField;
  /// How ready the cell is to rain. Any cell, since the map repeats.
  pub fn ready(&self, ix: i64, iz: i64) -> u8;
}

// haiku_world, sky_levels.rs: what the picture takes of the weather.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyLevels {
  pub rain: f32,
  pub thunder: f32,
  pub gather: f32,
  pub tower: f32,
  pub cover: f32,
  pub trace: f32,
}
impl SkyLevels {
  pub const CLEAR: SkyLevels;    // all 0
}

// haiku_render, twilight_tones.rs (2.1 to 2.3). Colours 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TwilightTones {
  pub(crate) level: f64,
  pub(crate) side: f64,          // 1 with the sun in the east, else -1
  pub(crate) colours: [[f64; 3]; 15],
  pub(crate) sun_tint: [f64; 3],
  pub(crate) under: f64,
  pub(crate) top: f64,
  pub(crate) graze: f64,
  pub(crate) front: f64,
  pub(crate) glow: f64,
  pub(crate) shafts: f64,
  pub(crate) warm: f64,
}
impl TwilightTones {
  /// None outside of the hours and under a shut sky.
  pub(crate) fn of(
    seed: i64,
    clock: &Clock,
    partial: f32,
    closed: f64,
  ) -> Option<TwilightTones>;
  pub(crate) fn colour(&self, name: TwilightColour) -> [f64; 3];
}
/// The fifteen of 2.3 in their order, in `twilight_colour.rs`.
pub(crate) enum TwilightColour { Zenith, SunHigh, /* ... */ ShadeFar }

// haiku_render, sky_look.rs: the functions of twilight.wgsl on the
// processor, with the same names. Colours 0 to 255.
pub(crate) fn light_mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3];
pub(crate) fn sunward(t: &TwilightTones, dir: Vec3) -> f64;
pub(crate) fn still_lit(t: &TwilightTones, dir: Vec3) -> f64;
pub(crate) fn twilight_sky(
  t: &TwilightTones,
  sun: Vec3,
  dir: Vec3,
) -> [f64; 3];
pub(crate) fn fog_behind(m: &SkyMood, fog: Rgb, dir: Vec3) -> [f64; 3];

// haiku_render, shower.rs: the struct Shower of section 9, field by field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shower {
  pub(crate) rows: [[f32; 4]; 11],
}
impl Shower {
  /// None while nothing has gathered.
  pub(crate) fn of(
    levels: SkyLevels,
    sky: &ShowerSky,
  ) -> Option<Shower>;
  pub(crate) fn depth(&self, ready: u8) -> f64;
  pub(crate) fn swell(&self, depth: f64) -> f64;
  pub(crate) fn core(&self, depth: f64) -> f64;
}
/// What of the frame goes into it (`shower_sky.rs`): the eye, the sun, the
/// tones of the day under the shut sky, the colour of a sunlit side, the
/// twilight, the render distance in blocks, the seconds, two flashes.
pub(crate) struct ShowerSky { /* ... */ }

// haiku_render, sky_mood.rs: what the hour and the weather make of a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkyMood {
  pub(crate) twilight: Option<TwilightTones>,
  pub(crate) shower: Option<Shower>,
  pub(crate) closed: f32,
  pub(crate) storm: f32,
  pub(crate) rain: f32,
  pub(crate) sun: Vec3,
  pub(crate) open: f64,
}
impl SkyMood {
  /// Neither twilight nor weather: the picture of today.
  pub(crate) fn plain(sun: Vec3) -> SkyMood;
  pub(crate) fn is_plain(&self) -> bool;
  pub(crate) fn twilight_rows(&self) -> [[f32; 4]; 21];
  pub(crate) fn shower_rows(&self) -> [[f32; 4]; 11];
}

// haiku_render, gpu_mood.rs: both uniforms, written once a frame.
pub(crate) struct GpuMood { /* two buffers of 336 and 176 bytes */ }
impl GpuMood {
  pub(crate) fn new(device: &wgpu::Device) -> GpuMood;
  pub(crate) fn write(&self, queue: &wgpu::Queue, mood: &SkyMood);
  pub(crate) fn twilight(&self) -> wgpu::BindingResource<'_>;
  pub(crate) fn shower(&self) -> wgpu::BindingResource<'_>;
}

// haiku_render, gpu_cloud_table.rs: the tables of a world on the GPU.
pub(crate) struct GpuCloudTable { /* seed, strengths, lumps, haze */ }
impl GpuCloudTable {
  pub(crate) fn of(gpu: &GpuDevice, map: &CloudMap) -> GpuCloudTable;
  pub(crate) fn seed(&self) -> i64;
}

// haiku_render, sky_constants.rs: every constant of section 7, and
pub(crate) enum SkyText { Twilight, Shower, CloudBase, CloudLight, Rain }
/// The constants, then the texts, then the shader's own.
pub(crate) fn sky_shader(texts: &[SkyText], own: &str) -> String;
```

Bindings. Every shader that takes a text declares the uniforms itself:

    world shaders   group 0: 0 frame, 1 twilight, 2 shower, 3 strengths
                    (3 for the vertex stage, for the light on the land)
    sky.wgsl        group 0: 0 sky, 1 sheet, 2 twilight
    clouds, rain    group 0: 0 cloud, 1 strengths, 2 lumps, 3 haze,
                             4 twilight, 5 shower
                    group 1: 0 depth; rain also 1 climate
    drops.wgsl      group 0: 0 frame, 1 twilight, 2 shower, 3 strengths,
                    group 1: 0 drops, 1 columns

`strengths` and `lumps` become `Rg8Uint`: strength, readiness. Four groups
are all the device is asked for, so nothing new gets a fifth. The bind group
of the frame is made again when the table is that of another world.

`cloud_base.wgsl` takes out of clouds.wgsl, unchanged, what rain.wgsl needs
too: `struct CloudFrame`, OPEN_SKY, STILL, `far_share`, `layer_span`,
`melted`, and adds `cloud_bytes`, `rise_at` (now with `gathered_rise`) and
for the rain `climate_at` and `dice` (section 9).

WHY FILES OF THEIR OWN: WGSL looks up every name, also in functions that
nobody calls. The first design put the light on the clouds, which names
`cloud` and `rise_at`, in front of the shaders of the land, and none of those
would have compiled. `check_final.py names` puts every finished text together
and looks each name up; the test with naga does the same for good.

Order of a frame on both ways, laid out by G: sky; land; far translucent;
[eye over 192: rain, bow]; clouds; near translucent; [eye under 192: rain,
bow]; what of the dragon is light; bolts and lights; drops; lines; hand. The
rain reads the copy of the depth that the clouds read.

Tests: the reference numbers of 2.2 to 2.4 and 5.1; no colour of a table
moves by more than 1 level a tick, also over tick 0; `of` is None at the ends
and under a shut sky; the rows of both structs in the order of the text (as
r587_the_shader_reads_the_cloud_rows...); every text parses with each shader
it stands before; with `SkyMood::plain` the picture is that of before, byte
by byte, on both ways; the table holds `ShowerField::ready` in every cell;
the first frame of a world makes no map.

### 8.2.1 What G has laid

Where this differs from 8.2 to 8.8, this is what stands in the code (R710).
All of it is `pub(crate)` in haiku_render, but for the crates that are named.

THE WORLD (A). `cloud_layer.rs` has CLOUD_WIND_WAY, MOST_COVER, FALL_FROM,
FALL_FULL, FALL_TOP and LEAN too, all of them `pub`. `World::shower_ready`,
`rain_depth` and `falls_at` are there as in 8.3, and `settle_weather`, which
does nothing yet. `Session::create` and the trip between dimensions call it,
so J has nothing to add there. `Weather::shown(&self, partial: f32) ->
SkyLevels` is there: gather is the rain level, tower the thunder level, cover
EVERYWHERE. `is_raining_at` and snowfall do not ask `falls_at` yet. The
figures of the command (ASK_LEAST and the others) are asked for in
haiku_game: as constants of `Weather` or in command.rs they need no new line
in a lib.rs.

THE MOOD (all).

```rust
pub(crate) struct SkyHour<'a> {        // sky_hour.rs, what `of` is given
  seed: i64, clock: &'a Clock, partial: f32,
  colours: (Rgb, Rgb),                 // sky and fog of the biome, clear
  eye_y: f64, open: f64, render_blocks: f64, seconds: f64,
  flashes: [[f32; 4]; 2],
}
impl SkyHour<'_> { fn reference(clock: &Clock) -> SkyHour<'_>; } // for tests
impl SkyMood {
  const PLAIN: SkyMood;
  fn plain(sun: Vec3) -> SkyMood;
  // R718: the twilight over the rain of today, until `of` can be asked.
  fn twilight_alone(seed: i64, time: (&Clock, f32), rain: f32, open: f64)
    -> SkyMood;
  fn of(levels: SkyLevels, hour: &SkyHour<'_>) -> SkyMood;
  fn is_plain(&self) -> bool;
  fn seen_through(&self) -> f64;       // R718: how far melted land is open
  fn has_rain(&self) -> bool;          // the rain level or `trace` is over 0
  fn twilight_rows(&self) -> [[f32; 4]; 21];
  fn shower_rows(&self) -> [[f32; 4]; 11];
}
```

`SkyMood` has two fields more, `gather: f32` and `tower: f32`. `Shower` has
`gathered_rise(&self, own: f64, value: u8, ready: u8) -> f64`,
`flash_at(&self, place: Vec3, reach: f64, tail: f64) -> f64`, `lane(&self,
row: usize, lane: usize) -> f64`, and `PLAIN_ROWS`; the function
`closed_by(levels: SkyLevels) -> f64` stands beside it. A test makes a mood
with `SkyMood::of(levels, &SkyHour::reference(&clock))`, the hour by which
the drawing tool was asked.

`Overhead<'a>` (overhead.rs, `Copy`) is new: the clouds over a place, given
from the eye in blocks. `swell_over(place)`, `depth_over(place)` and
`depth_of_rain(place)` are `Option<f64>`, None while nothing has gathered;
`mood()` is the mood of the frame. `shaders/overhead.wgsl` has the same for
the vertices of the land and for the drops: `ready_over(place)` and
`ready_of_rain(place)`, 0 to 1. It reads `frame.map_eye`, a new last row of
`struct Frame`.

THE OPEN SKY (B1). The mood is `SkyInput::hour`, since `mood` is that of the
End. `SkyRenderer::draw_hour(&self, fb: &mut Framebuffer, input: &SkyInput)`
draws the Overworld; `draw` stays. Binding 2 is there, and twilight.wgsl
stands before sky.wgsl. Built since (R712): both ways draw every mood.
`SkyInput::rain` is to be `SkyMood::closed`, and its colours the greys of it.
`GpuSkyUniform::of` panics when the End, the dream or a sky that is all fog
is given a mood that is not plain.

THE LAND (B2). `Fog::into_mood` and `Fog::over` are called where they belong.
Built since (R713): what is said here holds in every mood. `LightPair::one`,
`LightPair::under_the_sky(clear: (Rgb, f32), weather: (f32, f32), over:
&Overhead, room: (f32, [f32; 3])) -> LightPair` and `sample` are in
light_pair.rs, `weathered_light` and `weathered_tint` with them.
`LandLook<'a>` (land_look.rs) is what the texels of the land go through on
the processor: `solid(atlas, fade, v)`, `clear(atlas, fade, v)`,
`land_depth(frame)` before anything else is drawn and `lay_fog(frame, cam,
land)` over all of it. Its fields are lights, over, fog, new, render_blocks
and axes. `GpuLight::write` takes the pair and sends all of it.
`wind_at` asks for the swell over the banner already. A skin face and the
dragon carry one light each and no level of the sky (against 8.5), so they
take `twilight.halo.w`, as the flat batch does.

THE CLOUDS (C). `CloudMap::bytes` and `lump_bytes` are there, `CloudRays` has
`mood` and `in_mood`, and `CloudSky::under(ticks, closed, clock, partial)` is
the clear layer under a sky that is shut so far, for J. clouds.wgsl has all
of the shared texts before it. `rise_at` asks `gathered_rise` by itself.
Built since (R714): both ways draw every mood, and `CloudRays::rise` and
`cell_at` are there for whoever asks for the clouds of a mood.

THE RAIN (D). The entry points are in `shaders/rain_pass.wgsl`, finished, and
`shaders/rain.wgsl` is the text of section 9. `RainRays::draw(&self, fb, cam,
land: &[f32])`: `land` is one over the view depth, 0 for the open sky, from
before the clouds. `GpuRain::new(device, layouts)`, `write(&mut self, gpu,
climate)` and `draw(&self, device, layouts, pass, map: &BindGroup, depth:
&TextureView)`; the layouts are `GpuLayouts::cloud_map` and `rain_land`, and
the table of the climate a float texture that no sampler reads.
`veil_blend()` of gpu_clouds.rs is the blend. `RainClimate` has `revision()`
beside `follow` and `at`. On the processor `CloudRays::melted`,
`CloudRays::span` (`layer_span`) and `far_share` of cloud_rays.rs are
`pub(crate)` for the rain; C keeps their names.

THE DROPS (E). `RainDrops<'a>` (rain_drops.rs) is what falls in a frame:
over, columns, eye, speed, seconds, ahead, light, and `draw(&self, fb, cam)`.
`RainColumns` has `follow(&mut self, world, eye)`, called in every frame in
which it rains, and `revision()`. `GpuDrops::new(device, layouts)`,
`write(&mut self, gpu, layouts, drops, cam, size)` and `draw(&self, pass,
frame: &BindGroup) -> u32`, the draw calls. The layouts are
`GpuLayouts::frame` and `drops`; `struct Drops` is in shaders/drops.wgsl. The
dice of the drops is another one than that in cloud_base.wgsl (`dice` of
sky_drops.py: three lanes and a beat), so it goes into drops.wgsl. The
figures of the strokes of a splash are only in `_splashes` there, and not in
sky_constants.rs yet.

THE LIGHTNING (F). `flashes_of` as in 8.7, with NO_FLASHES. `push_bolts(glow:
&mut GlowBatch, entities: &EntityStore, partial: f32, eye: Vec3, fog: (&Fog,
f64))` is called for the land, before the lights of the dragon. In the game
`Session::tick_weather_voices` runs right after `World::tick_weather`, over
the field `weather_voices: WeatherVoices`; `self.audio` is at hand there for
`ready_weather`. The assertion in it goes with the first voice.

THE JOINING (J). `Renderer::draw_world` gets the mood from `hour_of`, right
after it knows whether the sky is the colour of the fog alone. All else in
the order of a frame is there and goes by `hour`: the climate and the columns
are asked for, the rain is before the clouds or behind the near water, the
drops after the lights. `GpuMood::new(device, queue)` and `write(&mut self,
queue, mood)`: a plain mood after a plain one writes nothing. The first
`GpuCloudTable` is `empty`, so its `seed()` is an `Option`. Built since
(R718): the twilight, see 8.8. Each `#[allow(dead_code)]` that is left in
lib.rs names the unit with which it goes.

### 8.3 A, the rules of the world

Files: world `weather.rs`, `weather_effects.rs`, `world.rs`,
`tests/spec_checks.rs`; save `level_data.rs`; game `command.rs`; player
`player.rs` (one test).

```rust
impl Weather {
  // New fields, none of them saved but `asked`.
  pub gather: f32, pub prev_gather: f32,
  pub tower: f32,  pub prev_tower: f32,
  pub cover: f32,  pub prev_cover: f32,
  pub asked: f32,

  /// `hour` is the seed and the game time, for `cover_at`.
  pub fn tick(&mut self, rng: &mut Rng, hour: (i64, u64)) -> Option<bool>;
  pub(crate) fn fade(&mut self, hour: (i64, u64), rule: bool);
  /// Puts the new levels where they belong when a world is read.
  pub fn settle(&mut self, hour: (i64, u64), rule: bool);
  /// The command: rain or thunder over the share `asked` of the land.
  pub fn ask(
    &mut self,
    kind: WeatherKind,
    duration: Option<u32>,
    asked: f32,
    rng: &mut Rng,
  );
  /// As `ask` with EVERYWHERE.
  pub fn set(&mut self, kind: WeatherKind, duration: Option<u32>,
             rng: &mut Rng);
  pub fn shown(&self, partial: f32) -> SkyLevels;
}
/// 5.2, wrapping arithmetic on 64 bits.
pub fn cover_at(seed: i64, time: u64) -> f64;

impl World {
  pub fn rain_depth(&self, x: f64, y: f64, z: f64) -> f64;
  pub fn falls_at(&self, pos: BlockPos) -> bool;
  pub fn is_raining_at(&self, pos: BlockPos) -> bool;
  /// How ready the clouds over a place are, 0 to 1, for the command.
  pub fn shower_ready(&self, x: f64, z: f64) -> f64;
  /// `Weather::settle` with the hour and the rule of this world.
  pub fn settle_weather(&mut self);
}
```

`ask` puts `cover` to `asked` at once while `gather` is 0, or an open spot
would not be rained on in the tick of the command, which tests of today ask
for. `World` holds the `ShowerField` in a `OnceLock`, so a test world that
never rains does not draw 9,000 numbers. `Session` calls `settle_weather`
after a world is read and after travel (two lines, written down for J).

Tests: 5.2 and 5.3 in numbers; `gather` is 0 at 2,400 ticks before a rain, 1
when it begins, 0 again 3,600 ticks after, and never under the rain level;
with the weather rule off, rain_time 1,200 and gather 0.5, it is 0 after
5,000 ticks, also after a save and a load; the cover is 0.35 within 0.02 when
a natural rain ends, and never moves by more than 0.004 while anything is
gathered; the least cover of a storm is 0.65; `is_raining_at` is false in the
sun and true under the shower at one tick, and the other way round some
thousand ticks later; no rain over y 216; a fire of age 0 in the sun outlasts
400 ticks of a rain that falls elsewhere, and one under it goes out at 0.2;
farmland in the sun dries, in the shower it is 7; snow lies only under the
shower, water freezes in both; no bolt outside of rain; after `weather rain`
it rains where the player stands, for readiness 0.05 to 0.95; after `set` it
rains at every loaded place to the end; `clear_now` leaves the clouds to
break up; the 14 bytes of `Weather` are those of today; a level without the
tag reads as `asked` 0; over 300 rains a place is wet in 50 to 80 percent of
the time; sleeping and `sky_darkening` as before in the sun and in the shower
of a storm. `spec_checks.rs` and `player.rs` set `raining = true` by hand and
then ask for rain at a place: they have to set `cover` too.

### 8.4 B1, the open sky

Files: `sky_renderer.rs`, `sky_bodies.rs`, `gpu_sky.rs`,
`gpu_sky_uniform.rs`, `sky_input.rs`, `shaders/sky.wgsl`.

```rust
pub(crate) struct SkyInput<'a> { /* as today, and */
  pub(crate) mood: &'a SkyMood,
}
impl SkyBodies {
  /// The same bodies in an evening and behind shut clouds (R712).
  pub(crate) fn in_mood(self, mood: &SkyMood) -> SkyBodies;
}
/// The light of a texel of the sun, 0 to 255 (`low_sun` in the text).
fn low_sun(tones: &TwilightTones, texel: Rgb) -> Rgb;
/// The share a star keeps (`star_left`).
fn star_left(mood: &SkyMood, dir: Vec3) -> f64;
```

In `fs_sky`, after today's glow, colours 0 to 255:

```wgsl
  if (twilight.zenith.w > 0.0) {
    let shown = mix(colour, twilight_sky(dir) * 255.0, twilight.zenith.w);
    var bayer = array<f32, 16>(
      0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
      3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0
    );
    let at = vec2<u32>(frag.xy) & vec2<u32>(3u);
    let dither = (bayer[at.y * 4u + at.x] + 0.5) / 16.0;
    colour = min(floor(shown + vec3<f32>(dither)), vec3<f32>(255.0));
  }
```

In `bodies_light` the rule of R707 stays: nothing below the end of the land,
and under the horizon a body fades once its middle is 9 degrees down. The sun
gets `low_sun(own / 255) * 255` while the level is over 0, and then goes over
the horizon as under it (`setting`). The cover is taken from the light after
it. The bodies, the built-in discs among them, are mixed toward the sky by
`twilight.sun.w`. `fs_star` multiplies its alpha by `star_left`. The cover,
the sink and the stars change in no pixel while the mood is plain.

Tests: a clear noon, midnight and the four end ticks byte for byte; the body
of the sun at 12,000 is brighter than the sky beside it on all four kinds of
sky; the sun of an evening is seen down to the end of the land and nowhere
once its middle is 13 degrees down; a star low in the west at 12,700 is under
0.3 of one in the east; no star under 6 degrees in rain; `twilight_sky` has
no step at the horizon.

### 8.5 B2, the land

Files: `fog.rs`, `light_map.rs`, `gpu_light.rs`, `gpu_frame.rs`,
`gpu_atlas.rs`, `texture_atlas.rs`, `gpu_terrain.rs`, `gpu_flat.rs`,
`gpu_skins.rs`, `gpu_dragon.rs`, `textured_draw.rs`, `flat_batch.rs` where it
takes fog, `banner_draw.rs`, the shaders terrain, flat, skin, dragon.

```rust
impl Fog {
  /// The fog into the sky of the hour. As `into_sky`, it comes last, and
  /// one with a ramp of its own keeps its colour.
  pub(crate) fn into_mood(self, mood: &SkyMood) -> Fog;
  /// `colour` behind the air and the fog; `open` is the sky level over 15.
  pub(crate) fn over(
    &self,
    colour: Rgb,
    offset: Vec3,
    open: f64,
    render_blocks: f64,
  ) -> Rgb;
}
/// The upper face of water: its colour and what its alpha goes to 1 by.
pub(crate) fn water_face(
  mood: &SkyMood,
  fog: Rgb,
  colour: Rgb,
  dir: Vec3,
  open: f64,
) -> (Rgb, f64);

/// The lights of a frame: where no cloud has gathered, where one has, and
/// that at the eye, which the creatures, the hand and the batches take.
pub(crate) struct LightPair {
  pub(crate) dry: LightMap,
  pub(crate) wet: LightMap,
  pub(crate) here: LightMap,
}
impl LightPair {
  pub(crate) fn one(light: LightMap) -> LightPair;
  pub(crate) fn sample(&self, block: f32, sky: f32, swell: f32) -> Rgb;
}
/// L246 with the share `less` of the lilac left out (3.3): LESS_LILAC once
/// clouds have gathered, and none before, so that the rain of today has the
/// light of today until the showers are built.
fn weathered_tint(clear: Rgb, blend: f32, less: f64) -> Rgb;
```

The texture of the light becomes 64 by 16: dry, wet, here, and `here` once
more, which nobody reads. With it a place on the texture is a whole number of
64ths, which a float holds exactly, so a clear day has the light of today to
the last bit. A vertex of a section reads the readiness at its place while
`shower.state.y > 0` and hands on `swell_of(depth_of(ready) - 0.02)`; the
fragment mixes the first two by it, and with 0 takes one sample as today. All
else takes the third table.
Creatures are close to the eye, so that is near enough.

`fog_mix` in the four shaders gets the light of the sky and ends with

```wgsl
  if (twilight.zenith.w > 0.0) {
    let dir = rel / max(length(rel), 0.001);
    return evening_fog(colour, frame.fog_colour.rgb, dir,
      cylinder / frame.fog_ramp.y, amount, open);
  }
```

with `open = in.light.y / 15` for sections and batches; skins and the dragon
have a sky level in their light; the flat batch, which has none, takes
`twilight.halo.w`, how open the sky is over the eye. The dream comes first,
as today: it has no twilight. With a fog of its own (fluid, Blindness) the
level is 0, and the shaders ask `frame.fog_flags.x` as well, since `into_mood`
leaves such a fog alone. `frame.fade_colour` gives way to `fog_behind` in the
same case, for a section that has not all faded in.

On the processor the fog of the land goes by the light of the sky at each
place, which a finished pixel does not know. So in an evening
`LandLook::solid` lays it texel by texel, and `lay_fog` leaves the pixels
alone that still have the depth of the land.

The lightning: `LightPair::under_the_sky` makes the two lights brighter by up
to FLASH_LAND, by how far the two of the mood are from the eye (3.6).

Water: the spare word of a tile is 1 for the End Portal and becomes 2 for the
upper face of water, so the test in `fs_opaque` goes from `!= 0u` to `== 1u`.
The shade cannot tell that face from the others, since water has shade in its
corners at every bank, but it has a tile of its own (`ROLE_TOP`). In
`fs_translucent`, before the fog, for word 2:

```wgsl
    let face = water_face(c.rgb, frame.fog_colour.rgb, dir, open);
    c = vec4<f32>(face.rgb, mix(c.a, 1.0, face.a));
```

`wind_at` of the banners becomes 1 + the swell over the banner.

Tests: `evening_fog` at the full amount is the colour of `twilight_sky`
behind it in five directions, one of them under the horizon; a pool under a
roof with sky light 0 at tick 12,300 draws byte for byte as today, and one
outside does not; the portal still draws as a portal; the strongest channel
of every cell of the light is that of today with LESS_LILAC 0 and with 0.65;
with nothing gathered the third table is the first; on a lake under a shut
sky at noon blue is at most 30 levels over red.

### 8.6 C, the clouds

Files: `cloud_map.rs` (the second byte), `cloud_sky.rs`, `cloud_rays.rs`,
`cloud_walk.rs`, `gpu_clouds.rs`, `gpu_cloud_uniform.rs`,
`shaders/clouds.wgsl`, new `shaders/cloud_light.wgsl`, new `cloud_light.rs`.

```rust
impl CloudMap {
  /// Strength and readiness of a cell, and the most of each of a lump.
  pub(crate) fn bytes(&self, ix: i64, iz: i64) -> (u8, u8);
  pub(crate) fn lump_bytes(&self, ix: i64, iz: i64) -> (u8, u8);
}
impl<'a> CloudRays<'a> {
  pub(crate) fn in_mood(self, mood: &'a SkyMood) -> CloudRays<'a>;
}
// cloud_light.rs: cloud_light.wgsl on the processor, the same names.
pub(crate) fn dusk_face(rays: &CloudRays<'_>, touch: &CloudTouch)
  -> [f64; 3];
pub(crate) fn cloud_tone(rays: &CloudRays<'_>, own: [f64; 3],
  touch: &CloudTouch) -> [f64; 3];
pub(crate) fn cloud_mist(rays: &CloudRays<'_>, own: [f64; 3], dir: Vec3,
  ready: u8) -> [f64; 3];
pub(crate) fn shafts(rays: &CloudRays<'_>, dir: Vec3) -> ([f64; 3], f64);
/// Where a ray came into a cloud (`cloud_touch.rs`): the face, the cell,
/// the direction, the true height and the distance.
pub(crate) struct CloudTouch { /* ... */ }
```

In clouds.wgsl: `heaps` spans up to `shower.levels.w` in place of MOST_RISE;
INNER_BLOCKS becomes `shower.view.y` while anything is gathered; `face_code`
gives the code of the face, `face_tone` its tone of today for `min(rise,
MOST_RISE)`, and `cloud_tone` goes over it; `fs_clouds` works out the colour
of the mist once a pixel (`mist_along`, from `cloud_mist`) and hands it on;
the haze hides `own + (1 - own) * 0.22 * swell` (`hidden_at`). `patches`
(Fast) takes `under_rain` of its cell, for the underside from below and for
the top from above, and the mean light of the evening (`patch_tone`). At the
end of `fs_clouds`, before the `discard`, with `part` as far as the land has
melted:

```wgsl
  var bare = part;
  if (land >= OPEN_SKY) {
    bare = 1.0;
  }
  if (twilight.zenith.w > 0.0 && bare > 0.0 && veil.share < 1.0
    && cloud.eye.z < 0.0) {
    let shaft = shafts(dir);
    let own = shaft.w * bare * (1.0 - veil.share);
    veil.colour = veil.colour + shaft.rgb * own;
    veil.share = veil.share + own;
  }
```

Tests: with a plain mood every height, colour and byte of the uniform is that
of today, at y 75, 193 and 240, Fancy and Fast; THE TOP OF A TOWER of 90
blocks with nothing higher toward the sun has `through` 1 and is at least 25
levels brighter than its shade; cloud over every cell on which rain falls
(six seeds); no lump is under its cells in nine weathers; no ray is given up
at 320 steps; the faces toward the sun are the brightest; a shaft reads
nothing with land, over the clouds and at noon; over 200 blocks away a top
and a side of one cell have the same `reach`; both ways draw the same clouds
in rain, storm and at dusk (needs a GPU, ignored by default, as
r587_both_ways...).

### 8.7 D, E and F

D, THE RAIN AND THE BOW. Files, all new: `rain_rays.rs`, `rainbow.rs`,
`rain_climate.rs`, `gpu_rain.rs`, `shaders/rain.wgsl`.

```rust
pub(crate) struct RainMet { /* veil, thick, distance, sunlit, liquid,
                               flashed: f64, as `struct Met` */ }
pub(crate) struct RainRays<'a> {
  pub(crate) clouds: CloudRays<'a>,
  pub(crate) mood: &'a SkyMood,
  pub(crate) climate: &'a RainClimate,
}
impl RainRays<'_> {
  pub(crate) fn met(&self, dir: Vec3, end: f64) -> RainMet;
  /// Colour with its share in it, and the share (`rain_before`).
  pub(crate) fn before(&self, dir: Vec3, end: f64) -> ([f64; 3], f64);
  pub(crate) fn draw(&self, fb: &mut Framebuffer, cam: &Camera,
                     depth: &[f32]);
}
/// What falls in 64 by 64 chunks about the eye: dry, and the snow line.
pub(crate) struct RainClimate { /* ... */ }
impl RainClimate {
  pub(crate) fn follow(&mut self, world: &World, eye: Vec3) -> bool;
  pub(crate) fn at(&self, x: f64, z: f64) -> (f64, f64);
}
impl GpuRain {
  pub(crate) fn new(device: &wgpu::Device, layouts: &GpuLayouts) -> GpuRain;
  pub(crate) fn write(&mut self, gpu: &GpuDevice, climate: &RainClimate);
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>,
                     map: &wgpu::BindGroup, land: &wgpu::BindGroup);
}
```

The blend is that of the clouds, and no depth is written. The entry point:

```wgsl
@fragment
fn fs_rain(
  @builtin(position) frag: vec4<f32>,
) -> @location(0) vec4<f32> {
  // dir, ground and land as in fs_clouds, from the copy of the depth.
  let part = melted(dir, ground, land);
  if (part >= 1.0) {
    land = OPEN_SKY;
  }
  var c = rain_before(dir, ground, land);
  if (part > 0.0 && part < 1.0) {
    c = mix(c, rain_before(dir, ground, OPEN_SKY), part);
  }
  if (c.a <= 0.0) {
    discard;
  }
  return c;
}
```

Tests: rain over a deep lake and over a shallow one gives the same pixel;
none before a wall in the dark; land that is lost in the fog differs by at
most 10 levels from the rain beside it (9 in the tool); the rings give no
line across a veil: with the folds off, the mean of a row of 480 by 270
changes by at most 4 levels to the next (3.4 in the tool); at the level 0 the
veil is the grey one of the day; bow: red outside, the second turned round,
darker between, its top at 42 minus the height of the sun, NONE UNDER A SHUT
SKY, none without rain, none in snow, none with the sun under -1 degree,
under 0.15 before land 60 blocks away; after a rain there is a bow and no
veil.

E, DROPS. Files, all new: `rain_drops.rs`, `rain_columns.rs`, `gpu_drops.rs`,
`shaders/drops.wgsl`. The uniform `Drops`, four rows: the eye wrapped to the
box (x, y, z) and the seconds; the speed of the eye and the count; the colour
of a drop and the width of a pixel; the colour of a flake and whether it is
the pass of the flakes. `RainColumns::follow(&mut self, world, eye)` fills
the 48 by 48 columns once a tick while it rains.

Tests: no drop under a roof, in a cave, over y 216 or in the sun beside a
shower; the same drop at the same place after the eye has moved; snow over
cold columns alone; nothing is drawn and no table filled without rain; both
ways put drop 17 at the same place.

F, LIGHTNING AND SOUNDS. Files: mobs `lightning_bolt.rs`; render new
`sky_flash.rs`, new `bolt_draw.rs`, `entity_model.rs` (`draw_bolt` goes);
audio `sound.rs`, `sound_group.rs`, `sound_bank.rs`, `device_output.rs`,
`audio.rs`; game `session/weather_voices.rs`, `settings.rs`,
`screen_layout/sounds.rs`.

```rust
/// The lightnings of a moment: strikes, and those inside of clouds, the
/// strongest first (3.6). East and south from the eye, height, strength.
pub(crate) fn flashes_of(
  world: &World,
  levels: SkyLevels,
  eye: Vec3,
  strikes: &[Vec3],
  partial: f32,
) -> [[f32; 4]; 2];
```

Tests: fire and damage still come with the first tick and once; the flashes
are the same after a reload and none under a depth of 0.10; thunder after
`distance / 17.15` ticks, once; no rain voice in snow, in the desert, in the
End and in the sun; the counts of 3.7, and the tests of today that name them:
`the_index_follows_the_all_order`,
`r524_every_sound_has_the_clips_of_its_event`,
`r524_the_volume_of_each_sound_is_one_the_table_lists` (Thunder joins the
exceptions), `r609_a_sound_is_in_a_group_of_the_table...`,
`r609_every_group_has_a_place...`, `r609_the_sounds_screen_has_a_slider...`,
and `r609_a_volume_of_nothing_known...`, which expects that `sound_weather=1`
is refused.

### 8.8 J, joining and measuring

Files: `renderer.rs`, `gpu_world.rs`, `gpu_world_frame.rs`, `session.rs`, the
`lib.rs`, docs.

THE FIRST PART IS DONE (R718): the twilight is on, the weather comes later.

- `hour_of` in renderer.rs gives the mood of a frame. The open sky of the
  Overworld has `SkyMood::twilight_alone`, by the seed of the world, as the
  clouds have it. In the End, the Nether and the dream, in a fluid or powder
  snow and for a blind player it is plain, or `GpuSkyUniform::of` would end
  the frame. Behind the menus it was never anything else.
- The rain of today keeps its look: the greys, the closed sheet of cloud, the
  darker light. The twilight lies over all of that with 1 - the rain level,
  so each of the two counts once, nothing jumps, and in full rain the frame
  is that of before. The tint of the sun goes back to white with it, since
  the rain of today does not hide the sun. There are no showers in the mood,
  so nobody asks for the units D and E.
- `Renderer::cloud_sky` gives `CloudSky::of` with the weather while the mood
  has no showers, and `CloudSky::under` as soon as it has. Without weather
  the two are the same layer.
- Land that has gone into the fog opens with the level (2.7).
- Between two ticks the hour goes on by `clock_part` in renderer.rs: by the
  part of the game tick while the day clock runs, by less while it is slow,
  and not at all while it stands still. Or an evening that somebody has
  stopped with `time pause` would tremble.
- The tests of both ways at dusk, in a morning and with rain on its way are in
  renderer.rs (r718_, they need a GPU). So is one that goes through all the
  places without an evening. Nobody has run them.

LEFT FOR THE WEATHER, once A, D, E and F are built: the points 1 and 2 below
(`hour_of` then asks `SkyMood::of`), the showers, the storm and the snow of
point 4, and the pictures and the measuring for all of it.

1. `SkyMood::of(scene, partial)` in place of `twilight_alone`: the levels from
   `Weather::shown`, `closed` and `storm` of 3.3, plain in the same places.
   In water the light of the land is then that of the whole rain, so between
   two showers it changes as the eye dives.
2. The old look of rain goes: `CloudSky::under` in every weather;
   `rain_sky`, `SkyTones::of` and `SkyInput::rain` get closed and storm.
   RAIN_SHORE, STORM_SHORE, RAIN_SHEET, STORM_SHEET and `in_weather` go with
   their tests (`r587_a_stronger_cell_is_never_lower_in_any_weather`,
   `r587_rain_comes_and_goes_without_a_jump`); the tests of the greys and of
   the glow in rain stay with `closed` for the rain level;
   `r572_weather_blends_the_sky_light...` learns of LESS_LILAC.
3. `settle_weather` after reading a world and after travel (called already).
4. The tests of both ways: clear day, dusk, showers, storm at dusk, shut sky,
   snow, over the clouds, at 160 by 90.
5. The pictures: the nine of section 1 as frames of the game, beside those of
   the tool, and one in motion: fly slowly at dusk and look at the shafts and
   at the far terraces, for nobody has seen them move.

MEASURING, with `--frame-bench` on the GPU, 109.6 degrees, 24 chunks, the
size of the owner's window, today's build beside the new one:

| Time   | Weather | Heights          | May cost more by (own) |
|--------|---------|------------------|------------------------|
| 6,000  | clear   | 75, 200, 240     | nothing                |
| 12,300 | clear   | 75, 200, 240     | 0.5 ms                 |
| 12,300 | showers | 75, 200, 240     | 1.0 ms                 |
| 12,300 | thunder | 75, 200, 240     | 1.0 ms                 |

If it is too dear, in this order: SHAFT_STEPS 12 to 8, RAIN_STEPS 24 to 16
(the veils get a little rougher), the sun on every third ring, drops 9,000 to
6,000. The seconds of the processor's way go into section 6.

### 8.9 S, a change of its own

An error of today: `monster_light` in `natural_spawner.rs` takes a darkness
of 10 whenever the thunder flag is on, also when no rain falls, which is some
8 percent of the time. L232 and L237 say that thunder without rain is a clear
sky, so monsters come by day where they should not. It should ask
`weather.kind() == WeatherKind::Thunder`. One line and one test, with this
design or without it.

## 9. The shader texts

These four files are finished. `check_final.py text` runs them, as text in
double precision, against sky_final.py in thirteen kinds of sky: evening,
morning, showers at noon, late and at dusk, half shut, shut, storm with
lightning, night, after a rain, from above by day and at dusk, snow and
desert. The largest difference is 0.23 of a level of 255, which is the
rounding of today's sky to bytes. No WGSL compiler has seen them; that is the
first test of G. Since then `low_sun` has lost its horizon (2.4, R712), and
`water_face` keeps a look straight down from a power of less than 0 (R713).

`strengths` and the others are tables, so the functions that read them stand
in `cloud_base.wgsl` and were not run:

```wgsl
// The strength and the readiness of a cell, or the most of each of its
// lump, 0 to 1.
fn cloud_bytes(cell: vec2<i32>, side: i32) -> vec2<f32> {
  let at = cell & vec2<i32>(MAP_CELLS - 1);
  if (side > 1) {
    let lump = textureLoad(lumps, at / vec2<i32>(LUMP_CELLS), 0).xy;
    return vec2<f32>(lump) / 255.0;
  }
  return vec2<f32>(textureLoad(strengths, at, 0).xy) / 255.0;
}

// The height of the cloud on a cell or the largest of its lump.
fn rise_at(cell: vec2<i32>, side: i32) -> f32 {
  let bytes = cloud_bytes(cell, side);
  let value = u32(bytes.x * 255.0 + 0.5);
  let own = cloud.rises[value >> 2u][value & 3u];
  if (shower.state.y <= 0.0) {
    return own;
  }
  return gathered_rise(own, bytes.x, bytes.y);
}

// How dry a place is and from which height it snows there. `from_eye` is in
// blocks, and the table has a texel for a chunk with the eye in the middle.
fn climate_at(from_eye: vec2<f32>) -> vec2<f32> {
  let at = vec2<i32>(floor(from_eye / 16.0)) + vec2<i32>(32);
  let inside = clamp(at, vec2<i32>(0), vec2<i32>(63));
  return textureLoad(climate, inside, 0).xy;
}

// An even number from 0 to 1 for each cell.
fn dice(cell: i32, salt: i32) -> f32 {
  let s = u32(cell) * 747796405u + u32(salt) * 2891336453u + 1u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return f32(((w >> 22u) ^ w) % 65536u) / 65535.0;
}
```

(The eye stands somewhere in its chunk; `climate_at` may add that offset, or
the table may be off by a chunk, which nobody sees.)

### twilight.wgsl

```wgsl
// The twilight, shared by every shader that shows the sky, the clouds, the
// fog or the water. Rust puts the constants in front of this text, from the
// ones the processor draws with. Each shader declares
//   @group(g) @binding(b) var<uniform> twilight: Twilight;
// at a place of its own. While twilight.zenith.w, the level, is 0 and
// twilight.sun.w, how far the sky is shut, is 0, none of this is called.
//
// Nothing here may name what only clouds.wgsl has. WGSL looks up every
// name, also in functions that nobody calls.

struct Twilight {
  // The sky, each colour multiplied by itself, 0 to 1. The last lanes: the
  // level, the side of the sun (1 east, -1 west), the light on an underside
  // and on a top, what cloud takes of it, the place of the edge of the
  // night, the glow about the sun, the shafts, how open the sky is over the
  // eye.
  zenith: vec4<f32>,
  deep: vec4<f32>,
  sun_high: vec4<f32>,
  sun_mid: vec4<f32>,
  sun_low: vec4<f32>,
  far_high: vec4<f32>,
  far_mid: vec4<f32>,
  far_low: vec4<f32>,
  halo: vec4<f32>,
  // Colours as they are, 0 to 1.
  glow: vec4<f32>,
  mist_near: vec4<f32>,
  mist_far: vec4<f32>,
  lit_near: vec4<f32>,
  lit_far: vec4<f32>,
  ember_near: vec4<f32>,
  ember_far: vec4<f32>,
  shade_near: vec4<f32>,
  shade_far: vec4<f32>,
  shaft_dark: vec4<f32>,
  // The direction of the sun, and how far the sky is shut.
  sun: vec4<f32>,
  // What the rim of its picture is multiplied by, and the rain level.
  sun_tint: vec4<f32>,
}

// Two colours mixed as light, `t` of the way from a to b. So orange and blue
// meet in rose and not in grey.
fn light_mix(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> {
  return sqrt(max(a * a + (b * b - a * a) * t, vec3<f32>(0.0)));
}

// How far a direction looks to the side of the sun, 0 to 1.
fn sunward(dir: vec3<f32>) -> f32 {
  let s = 0.5 + 0.5 * dir.x * twilight.deep.w;
  return s * s * (3.0 - 2.0 * s);
}

// How much of the sun the clouds in a direction still have, 0 to 1.
fn still_lit(dir: vec3<f32>) -> f32 {
  let front = twilight.far_high.w;
  let place = dir.x * twilight.deep.w;
  return smoothstep(front - FRONT_HALF, front + FRONT_HALF, place);
}

// The empty sky of the twilight along a unit direction, 0 to 1.
fn twilight_sky(dir: vec3<f32>) -> vec3<f32> {
  let w = sunward(dir);
  let e = exp2(-abs(dir.y) * mix(FAR_LAYERS, SUN_LAYERS, w));
  var top = twilight.zenith.rgb;
  var high = mix(twilight.far_high.rgb, twilight.sun_high.rgb, w);
  var far_mid = twilight.far_mid.rgb;
  if (dir.y < 0.0) {
    top = twilight.deep.rgb;
    high = twilight.deep.rgb;
    far_mid = twilight.far_low.rgb;
  }
  let mid = mix(far_mid, twilight.sun_mid.rgb, w);
  let low = mix(twilight.far_low.rgb, twilight.sun_low.rgb, w * w);
  var c = top + (high - top) * e.x + (mid - high) * e.y + (low - mid) * e.z;
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  let strong = twilight.far_mid.w;
  c = mix(c, twilight.halo.rgb, HALO_SHARE * strong * pow(near, HALO_POWER));
  let glare = GLARE_SHARE * strong * pow(near, GLARE_POWER);
  c = mix(c, twilight.halo.rgb, glare);
  return sqrt(max(c, vec3<f32>(0.0)));
}

// The colour of the fog in a direction: `fog` is that of the frame, already
// grey as far as the sky is shut.
fn fog_behind(fog: vec3<f32>, dir: vec3<f32>) -> vec3<f32> {
  return mix(fog, twilight_sky(dir), twilight.zenith.w);
}

// The land in the thin violet air of the evening and in the fog. `away` is
// how far it is as a share of the render distance, `amount` that of the fog,
// and `open` the level of the light of the sky there over 15.
fn evening_fog(
  colour: vec3<f32>,
  fog: vec3<f32>,
  dir: vec3<f32>,
  away: f32,
  amount: f32,
  open: f32,
) -> vec3<f32> {
  let level = twilight.zenith.w;
  let behind = fog_behind(fog, dir);
  let part = smoothstep(AIR_START, 1.0, away);
  let w = sunward(dir);
  let shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  let air = mix(shade, behind, part);
  let seen = mix(colour, air, AIR_SHARE * level * part * open);
  return mix(seen, behind, amount);
}

// The upper face of water with the sky in it: that of the evening, or the
// grey one of a shut sky. The last lane is the share, by which the alpha of
// the water goes toward 1.
fn water_face(
  colour: vec3<f32>,
  fog: vec3<f32>,
  dir: vec3<f32>,
  open: f32,
) -> vec4<f32> {
  let level = twilight.zenith.w;
  let closed = twilight.sun.w;
  let full = max(level, closed);
  if (full <= 0.0) {
    return vec4<f32>(colour, 0.0);
  }
  let up = abs(dir.y);
  // A look straight down may come out a hair longer than 1.
  let slant = max(1.0 - up, 0.0);
  var share = WATER_LEAST + WATER_MORE * pow(slant, WATER_POWER);
  share = (share + (1.0 - share) * WATER_RAIN * closed) * full * open;
  let back = normalize(vec3<f32>(dir.x, up * WATER_DRAW, dir.z));
  let grey = fog * mix(1.0, WATER_GREY, closed);
  let sky = mix(grey, twilight_sky(back), level / full);
  return vec4<f32>(light_mix(colour, sky, share), share);
}

// The light of a texel of the picture of the sun, 0 to 1: a hot body and a
// rim in the glow. It sinks behind the land and is not cut by the horizon,
// which is the matter of sky.wgsl (R707, R712).
fn low_sun(texel: vec3<f32>) -> vec3<f32> {
  let level = twilight.zenith.w;
  let body = smoothstep(SUN_CORE_START, SUN_CORE_END, texel.b) * level;
  let bright = max(texel.r, max(texel.g, texel.b));
  let tinted = texel * twilight.sun_tint.rgb;
  let rim = mix(tinted, twilight.glow.rgb * bright, SUN_RIM * level);
  return mix(rim, SUN_HOT * bright, body);
}

// The share that a star keeps: little beside the sunset, and none low over
// the horizon while it rains.
fn star_left(dir: vec3<f32>) -> f32 {
  let bright = sunward(dir) * exp2(-max(dir.y, 0.0) * STAR_SLOPE);
  let low = 1.0 - smoothstep(RAIN_STARS_START, RAIN_STARS_END, dir.y);
  return (1.0 - STAR_GLOW * twilight.zenith.w * bright)
    * (1.0 - twilight.sun_tint.w * low);
}
```

### shower.wgsl

```wgsl
// The showers: how deep in one a cell of the cloud map lies, and what that
// makes of its cloud. For clouds.wgsl, rain.wgsl, drops.wgsl and the
// vertices of the land. Each declares
//   @group(g) @binding(b) var<uniform> shower: Shower;
// While shower.state.y is 0 nothing has gathered and none of it is called.

struct Shower {
  // The share of the land under rain clouds, how far young clouds have
  // swollen, the storm, and the depth at which rain is full.
  state: vec4<f32>,
  // How far the sky is shut, the rain, the last thin rain, and the height
  // of the highest cloud there may be.
  levels: vec4<f32>,
  // How dark the clouds are by their age, how far one sees inside of one,
  // how far the eye is over the layer, and the seconds.
  view: vec4<f32>,
  // The way of the wind, east and south, the render distance in blocks,
  // and one over the blocks of rain that hide what is behind them.
  wind: vec4<f32>,
  // The horizon of the day, already grey as far as the sky is shut, and how
  // much of a day it is, 0 at night.
  horizon: vec4<f32>,
  // Today's glow over the horizon, and its strength.
  dusk: vec4<f32>,
  // The colour of a cloud's side that looks at the sun, by day, and how low
  // the sun is.
  side: vec4<f32>,
  // The direction of the sun, and how much of it comes over the horizon.
  sun: vec4<f32>,
  // The sunlight on the rain, and how much of a bow its height allows.
  shine: vec4<f32>,
  // The two strongest lightnings: from the eye east and south, the height
  // over 192, and the strength.
  flash_a: vec4<f32>,
  flash_b: vec4<f32>,
}

// How deep in a shower a cell of the readiness `ready`, 0 to 1, lies.
fn depth_of(ready: f32) -> f32 {
  return ready - (1.0 - shower.state.x);
}

// How far the clouds have swollen at a depth, 0 to 1.
fn swell_of(depth: f32) -> f32 {
  return shower.state.y * smoothstep(SWELL_START, SWELL_END, depth);
}

// How near to the middle of its shower a depth is, 0 to 1.
fn core_of(depth: f32) -> f32 {
  return smoothstep(FALL_FROM, shower.state.w, depth);
}

// The height of a cloud whose cell has the byte `value` and the readiness
// `ready`, both 0 to 1. `own` is its height in clear weather.
fn gathered_rise(own: f32, value: f32, ready: f32) -> f32 {
  let depth = depth_of(ready);
  let swell = swell_of(depth);
  if (swell <= 0.0) {
    return own;
  }
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * value;
  let lifted = strength + SWELL * swell;
  if (lifted <= 0.0) {
    return own;
  }
  let high = max(floor(sqrt(lifted) * MOST_RISE + 0.5), LEAST_RISE);
  let more = mix(TALL_RAIN, TALL_STORM, shower.state.z)
    * smoothstep(0.0, 1.0, swell)
    * smoothstep(TALL_START, TALL_END, strength) * core_of(depth);
  let tall = min(floor(high * (1.0 + more) + 0.5), MOST_TALL);
  return max(tall, own);
}

// What the lightnings of the frame add at a place from the eye: `reach` is
// how far their light goes, in blocks, `tail` how much of it goes on.
fn flash_at(place: vec3<f32>, reach: f32, tail: f32) -> f32 {
  let a = (place - shower.flash_a.xzy) / reach;
  let b = (place - shower.flash_b.xzy) / reach;
  let near_a = dot(a, a);
  let near_b = dot(b, b);
  let one = exp(-near_a) + tail * exp(-near_a / 7.0);
  let two = exp(-near_b) + tail * exp(-near_b / 7.0);
  return min(one * shower.flash_a.w + two * shower.flash_b.w, 1.0);
}
```

### cloud_light.wgsl

```wgsl
// The light on the clouds, for clouds.wgsl alone: at dusk and under rain.
// It stands behind twilight.wgsl and shower.wgsl and uses `cloud`,
// `rise_at` and `cloud_bytes` of clouds.wgsl.

// The faces, as `face_code` gives them.
const FACE_TOP: u32 = 0u;
const FACE_UNDER: u32 = 1u;
const FACE_ACROSS: u32 = 2u;
const FACE_WEST: u32 = 3u;
const FACE_EAST: u32 = 4u;

// How much of the low sun a face gets by the way it looks, before a slope.
fn face_reach(face: u32) -> f32 {
  if (face == FACE_TOP) {
    return twilight.sun_mid.w;
  }
  if (face == FACE_UNDER) {
    return twilight.sun_high.w;
  }
  if (face == FACE_ACROSS) {
    return ACROSS_SIDE;
  }
  if ((face == FACE_EAST) == (twilight.deep.w > 0.0)) {
    return SUNWARD_SIDE;
  }
  return LEE_SIDE;
}

// The shade of a cloud `rise` blocks high in a direction, at dusk.
fn dusk_shade(dir: vec3<f32>, rise: f32) -> vec3<f32> {
  let shade =
    mix(twilight.shade_far.rgb, twilight.shade_near.rgb, sunward(dir));
  return shade * (THIN_SHADE - THICK_SHADE * min(rise / MOST_RISE, 1.0));
}

// The face of a cloud in the light of the low sun. `rise` is its true
// height, `y` the height over 192 where the ray came in, and `entry` how far
// away that is. Three reads of the map.
fn dusk_face(
  face: u32,
  cell: vec2<i32>,
  dir: vec3<f32>,
  rise: f32,
  y: f32,
  entry: f32,
) -> vec3<f32> {
  let side = i32(twilight.deep.w);
  let first = rise_at(cell + vec2<i32>(AHEAD_1 * side, 0), 1);
  let second = rise_at(cell + vec2<i32>(AHEAD_2 * side, 0), 1);
  let third = rise_at(cell + vec2<i32>(AHEAD_3 * side, 0), 1);
  let ahead = vec3<f32>(first, second, third);
  let cover = max(ahead - vec3<f32>(y), vec3<f32>(0.0));
  let through = exp2(-dot(cover, TAKES) * twilight.sun_low.w);
  // Steps far away are not told apart: each has the light of its slope.
  var reach = face_reach(face);
  if (face != FACE_UNDER) {
    let lean = twilight.sun_mid.w + SLOPE_GAIN * (rise - first);
    let soft = clamp(lean, SLOPE_LEAST, 1.0);
    var own = SLOPE_SIDE;
    if (face == FACE_TOP) {
      own = SLOPE_TOP;
    }
    let far = smoothstep(SLOPE_START, SLOPE_END, entry);
    reach = mix(reach, soft, own + (1.0 - own) * far);
  }
  let still = still_lit(dir);
  let lit = through * reach * still;
  let w = sunward(dir);
  let shade = dusk_shade(dir, rise);
  let ember = mix(twilight.ember_far.rgb, twilight.ember_near.rgb, w);
  let full = mix(twilight.lit_far.rgb, twilight.lit_near.rgb, w);
  let c = mix(mix(shade, ember, lit), mix(ember, full, lit), lit);
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  let rim = pow(near, RIM_POWER) * exp2(-rise / TWILIGHT_RIM);
  return mix(c, twilight.glow.rgb, RIM_SHARE * rim * still);
}

// What a rain cloud leaves a face of the light, in x, and how much of a
// rain cloud it is, in y. `bytes` are those of the cell, 0 to 1.
fn under_rain(face: u32, bytes: vec2<f32>, y: f32) -> vec2<f32> {
  let swell = swell_of(depth_of(bytes.y));
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * bytes.x;
  let thick = smoothstep(UNDER_START, UNDER_END, strength);
  let under = mix(UNDER_THIN, UNDER_THICK, thick)
    * mix(1.0, UNDER_STORM, shower.state.z * swell);
  let way = smoothstep(-4.0, SIDE_BLOCKS, y);
  var left = mix(under * 1.15, 1.0, way);
  if (face == FACE_UNDER) {
    left = under;
  }
  if (face == FACE_TOP) {
    left = mix(0.93, 1.0, way);
  }
  return vec2<f32>(left, swell * shower.view.x);
}

// The colour of a face. `own` is that of today, for a cloud of no more than
// MOST_RISE blocks, and `place` where the ray came in, from the eye.
fn cloud_tone(
  own: vec3<f32>,
  face: u32,
  cell: vec2<i32>,
  dir: vec3<f32>,
  rise: f32,
  entry: f32,
) -> vec3<f32> {
  let level = twilight.zenith.w;
  let at = clamp(cloud.eye.z + dir.y * entry, 0.0, rise);
  var c = own;
  var k = 1.0;
  if (shower.state.y > 0.0) {
    let rain = under_rain(face, cloud_bytes(cell, 1), at);
    k = mix(1.0, rain.x, rain.y);
    c = c * k * mix(vec3<f32>(1.0), COOL, rain.y * (1.0 - rain.x));
  }
  if (level > 0.0) {
    var y = at;
    if (face == FACE_TOP) {
      y = rise;
    }
    if (face == FACE_UNDER) {
      y = 0.0;
    }
    var dusk = dusk_face(face, cell, dir, rise, y, entry);
    if (k < 1.0) {
      let deep = dusk_shade(dir, rise) * mix(SHADE_LEAST, 1.0, k);
      dusk = light_mix(deep, dusk, k * k);
    }
    c = mix(c, dusk, level);
  }
  if (shower.flash_a.w > 0.0) {
    let place = vec3<f32>(0.0, cloud.eye.z, 0.0) + dir * entry;
    c = mix(c, FLASH_TONE, flash_at(place, FLASH_BLOCKS, 0.4));
  }
  return c;
}

// The haze and the inside of a cloud. `own` is the colour of today and
// `ready` the readiness of the cell where the ray meets y 192.
fn cloud_mist(own: vec3<f32>, dir: vec3<f32>, ready: f32) -> vec3<f32> {
  var k = 1.0;
  if (shower.state.y > 0.0) {
    let swell = smoothstep(0.3, 1.0, swell_of(depth_of(ready)));
    let left = mix(MIST_RAIN, MIST_STORM, shower.state.z);
    k = mix(1.0, mix(left, 0.9, shower.view.z), swell);
  }
  let level = twilight.zenith.w;
  if (level <= 0.0) {
    return own * k;
  }
  let w = sunward(dir);
  let still = still_lit(dir);
  let shine = mix(twilight.mist_far.rgb, twilight.mist_near.rgb, w);
  let shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  let near = max(dot(dir, twilight.sun.xyz), 0.0);
  var c = mix(shade, shine, MIST_LIGHT * still);
  c = mix(c, twilight.glow.rgb, MIST_GLOW * pow(near, RIM_POWER) * still);
  if (k < 1.0) {
    c = light_mix(shade * mix(SHADE_LEAST, 1.0, k), c, k * k);
  }
  return mix(own * k, c, level);
}

// The shafts of light over the open sky: their colour, and their share in
// the last lane. Nothing is read where the share is 0.
fn shafts(dir: vec3<f32>) -> vec4<f32> {
  let none = vec4<f32>(0.0, 0.0, 0.0, 0.0);
  let under = smoothstep(0.0, SHAFT_UNDER, -cloud.eye.z);
  let sun = vec3<f32>(twilight.sun.x, max(twilight.sun.y, SHAFT_SUN), 0.0);
  let near = max(dot(dir, sun), 0.0);
  let disc = smoothstep(DISC_START, DISC_END, dot(dir, twilight.sun.xyz));
  let share = SHAFT_SHARE * twilight.far_low.w * twilight.zenith.w
    * pow(near, SHAFT_POWER) * smoothstep(0.0, SHAFT_FOOT, dir.y)
    * under * (1.0 - disc) - SHAFT_LEAST;
  if (share <= 0.0) {
    return none;
  }
  var shut = 0.0;
  for (var i = 0u; i < SHAFT_STEPS; i = i + 1u) {
    let part = (f32(i) + 0.5) / f32(SHAFT_STEPS);
    let to = mix(dir, sun, part * SHAFT_REACH);
    let place = cloud.eye.xy + to.xz * (-cloud.eye.z / to.y / CELL_BLOCKS);
    let rise = rise_at(vec2<i32>(floor(place)), 1);
    shut = shut + (1.0 - 0.5 * part) * min(rise / SHAFT_FULL, 1.0);
  }
  // The weights 1 - part / 2 have the mean 3 / 4.
  let open = exp2(-SHAFT_DENSE * shut / (0.75 * f32(SHAFT_STEPS)));
  let c = mix(twilight.shaft_dark.rgb, twilight.glow.rgb, open);
  return vec4<f32>(c, share);
}
```

### rain.wgsl

```wgsl
// The falling rain far away and the rainbow in it: one triangle over the
// frame, only while it rains or a last thin rain hangs in the air. It reads
// the uniform and the tables of the clouds and the copy of the depth, and
// writes no depth. In front of it stand twilight.wgsl and shower.wgsl.

// What a ray meets of the rain.
struct Met {
  // The optical depth of the rain that is drawn.
  veil: f32,
  // The same with the last thin rain, which only holds a bow.
  thick: f32,
  // How far away it is in the mean.
  distance: f32,
  // The share of what one sees of it that the sun reaches.
  sunlit: f32,
  // The share that is water and not snow.
  liquid: f32,
  // The light of the lightning on it.
  flashed: f32,
}

// The place on the map in cells out of which the rain falls that is at
// `from` from the eye, whose height is `height` under y 192.
fn rain_cell(from_eye: vec2<f32>, height: f32) -> vec2<i32> {
  let drift = shower.wind.xy * (LEAN * min(height, 0.0));
  let place = cloud.eye.xy + (from_eye + drift) / CELL_BLOCKS;
  return vec2<i32>(floor(place));
}

// How hard it rains where a ray is `ring` blocks away over the ground: what
// is drawn, and that with the last thin rain. One read.
fn rain_on_ring(dir: vec3<f32>, ground: f32, ring: f32) -> vec2<f32> {
  let way = ring / ground;
  let low = RAIN_DEEP - CLOUD_BASE;
  let height = clamp(cloud.eye.z + dir.y * way, low, 0.0);
  let bytes = cloud_bytes(rain_cell(dir.xz * way, height), 1);
  let fall = shower.levels.y * core_of(depth_of(bytes.y));
  var thin = fall;
  if (shower.levels.z > 0.0) {
    let last = smoothstep(
      FALL_FROM, TRACE_FULL, bytes.y - (1.0 - TRACE_COVER)
    );
    thin = max(fall, shower.levels.z * last);
  }
  let strength = STRENGTH_FLOOR + (1.0 - STRENGTH_FLOOR) * bytes.x;
  let more = mix(SHAFT_THIN, SHAFT_THICK,
    smoothstep(SHAFT_START, SHAFT_END, strength));
  // From over the clouds a veil past the last land dissolves downward.
  let gone = smoothstep(FOOT_START, FOOT_END, ring / shower.wind.z)
    * shower.view.z;
  let foot = smoothstep(FOOT_LOW, FOOT_HIGH, height + CLOUD_BASE);
  let seen = more * mix(1.0, foot, gone) * far_share(ring);
  return vec2<f32>(fall, thin) * seen;
}

// The share of the sun that a place under the clouds gets. One read, and
// none for a sun that shines in under all of them.
fn sun_on(place: vec3<f32>) -> f32 {
  let low = shower.sun.w;
  let aside = 1.0 - smoothstep(SUN_UNDER_LOW, SUN_UNDER_HIGH, shower.sun.y);
  if (low <= 0.0 || aside >= 1.0) {
    return low;
  }
  let way = -min(place.y, 0.0) / max(shower.sun.y, SUN_UNDER_LOW);
  let at = cloud.eye.xy + (place.xz + shower.sun.xz * way) / CELL_BLOCKS;
  let ready = cloud_bytes(vec2<i32>(floor(at)), 1).y;
  return low * mix(1.0 - swell_of(depth_of(ready)), 1.0, aside);
}

// The distance over the ground of the ring `number`.
fn ring_at(number: f32) -> f32 {
  return FAR_END * pow(number / RAIN_STEPS, RAIN_POWER);
}

// The rain along a ray up to `end`. The rings are the same for every slope,
// so a curtain hangs straight and no line runs across it.
fn rain_met(dir: vec3<f32>, ground: f32, end: f32) -> Met {
  var met = Met(0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
  let flat = max(ground, 0.000001);
  let last = min(end, FAR_END / flat);
  // Water writes no depth, so rain ends at the level of the sea. A ray that
  // is still over it where the land ends goes on down.
  var low = RAIN_FLOOR - CLOUD_BASE;
  if (cloud.eye.z + dir.y / flat * shower.wind.z >= low) {
    low = RAIN_DEEP - CLOUD_BASE;
  }
  let span = layer_span(dir.y, low, 0.0, last);
  if (span.x >= span.y) {
    return met;
  }
  let away = pow(span.x * flat / FAR_END, 1.0 / RAIN_POWER);
  var number = min(floor(RAIN_STEPS * away), RAIN_STEPS - 1.0);
  var ring = ring_at(number);
  var here = rain_on_ring(dir, flat, ring);
  let back = SUN_THROUGH * max(-dot(dir, shower.sun.xyz), 0.0);
  let near = mix(NEAR_RAIN, 1.0, shower.levels.x);
  var sun = 1.0;
  var front = 0.0;
  var water = 0.0;
  for (var i = 0u; i < RAIN_RINGS; i = i + 1u) {
    if (number >= RAIN_STEPS || ring / flat >= span.y) {
      break;
    }
    let beyond = ring_at(number + 1.0);
    let after = rain_on_ring(dir, flat, beyond);
    let into = max(ring / flat, span.x);
    let until = min(beyond / flat, span.y);
    let way = 0.5 * (into + until);
    let share = (way * flat - ring) / (beyond - ring);
    let place = vec3<f32>(0.0, cloud.eye.z, 0.0) + dir * way;
    let high = place.y + CLOUD_BASE;
    let climate = climate_at(place.xz);
    let dry = mix(1.0, 0.7 * smoothstep(DRY_LOW, DRY_HIGH, high), climate.x);
    let shown = cloud.eye.w + (1.0 - cloud.eye.w)
      * smoothstep(RAIN_SHELTER_START, RAIN_SHELTER_END, way);
    let close = near + (1.0 - near) * smoothstep(NEAR_START, NEAR_END, way);
    let part = mix(here, after, share)
      * (shower.wind.w * dry * max(until - into, 0.0) * shown * close);
    if (number - 2.0 * floor(0.5 * number) < 0.5) {
      sun = sun_on(place);
    }
    let veiled = met.thick + 0.5 * part.y;
    let seen = part.y * exp(-veiled);
    front = front + seen;
    met.sunlit = met.sunlit + seen * sun * exp(-back * veiled);
    if (shower.flash_a.w > 0.0) {
      let level = vec3<f32>(place.x, shower.flash_a.z, place.z);
      met.flashed = met.flashed
        + seen * flash_at(level, FLASH_RAIN_BLOCKS, 0.0);
    }
    met.veil = met.veil + part.x;
    met.thick = met.thick + part.y;
    met.distance = met.distance + part.y * way;
    let snow = smoothstep(-10.0, 10.0, high - climate.y);
    water = water + part.y * (1.0 - snow);
    here = after;
    ring = beyond;
    number = number + 1.0;
  }
  if (met.thick > 0.000001) {
    met.distance = met.distance / met.thick;
    met.sunlit = met.sunlit / front;
    met.flashed = met.flashed / front;
    met.liquid = water / met.thick;
  }
  return met;
}

// Smooth noise along a line, 0 to 1, that changes in 2.5 seconds.
fn slow_noise(at: f32, salt: i32) -> f32 {
  let beat = shower.view.w / 2.5;
  let first = i32(floor(beat));
  let part = smoothstep(0.0, 1.0, beat - floor(beat));
  let a = line_noise(at, salt * 1000 + first);
  let b = line_noise(at, salt * 1000 + first + 1);
  return mix(a, b, part);
}

fn line_noise(at: f32, salt: i32) -> f32 {
  let cell = i32(floor(at));
  let part = smoothstep(0.0, 1.0, at - floor(at));
  return mix(dice(cell, salt), dice(cell + 1, salt), part);
}

// How much denser than its mean the rain is, in curtains that are bound to
// the compass and lean with the wind.
fn curtains(dir: vec3<f32>, met: Met) -> f32 {
  let across = dir.z * shower.wind.x - dir.x * shower.wind.y;
  let side = sign(across) * min(abs(across) * 2.0, 1.0);
  let angle = atan2(dir.x, dir.z) - side * LEAN * dir.y;
  let total = 0.5 * slow_noise(angle / 0.055, 0)
    + 0.3 * slow_noise(angle / 0.019, 1)
    + 0.2 * slow_noise(angle / 0.007, 2);
  let tower = shower.state.z;
  let start = mix(CURTAIN_NEAR, CURTAIN_NEAR_STORM, tower);
  let full = mix(CURTAIN_FAR, CURTAIN_FAR_STORM, tower);
  let soft = CURTAIN_SHARE * met.liquid
    * smoothstep(start, full, met.distance)
    * (1.0 - smoothstep(CURTAIN_UP_START, CURTAIN_UP_END, dir.y))
    * smoothstep(CURTAIN_DOWN_START, CURTAIN_DOWN_END, dir.y);
  return 1.0 + soft * (total * 2.0 - 1.0);
}

// Rain by day: a darker grey of the horizon, paler where the sun is on it.
fn day_veil(dir: vec3<f32>, behind: vec3<f32>, met: Met) -> vec3<f32> {
  let closed = shower.levels.x;
  let tower = shower.state.z;
  let high =
    smoothstep(-80.0, 0.0, cloud.eye.z + dir.y * met.distance);
  let steep = smoothstep(0.0, 0.7, dir.y) * closed;
  var shade = mix(VEIL_SHOWER, VEIL_CLOSED, closed);
  shade = shade * mix(1.0, VEIL_STORM, tower);
  shade = mix(max(shade, VEIL_NIGHT), shade, shower.horizon.w);
  shade = shade * mix(1.0, VEIL_TOP, high * (1.0 - closed));
  shade = shade * mix(1.0, mix(VEIL_STEEP, VEIL_STEEP_STORM, tower), steep);
  shade = mix(shade, VEIL_SNOW, 1.0 - met.liquid);
  let grey = vec3<f32>(dot(behind, vec3<f32>(0.30, 0.59, 0.11)));
  let own = mix(behind, grey, VEIL_GREY * (1.0 - closed))
    * COOL_VEIL * shade;
  let low = shower.side.w;
  let lit = mix(behind * VEIL_SUN, shower.side.rgb, low);
  let toward = dot(dir, shower.sun.xyz);
  let gain = VEIL_GAIN.x + VEIL_GAIN.y * max(-toward, 0.0)
    + VEIL_GAIN.z * pow(max(toward, 0.0), 8.0) + VEIL_GAIN.w * low;
  return mix(own, lit,
    clamp(gain * met.sunlit, 0.0, 1.0) * (1.0 - closed));
}

// Rain at dusk: violet in the shade, gold and rose in the light.
fn dusk_veil(dir: vec3<f32>, flat: vec3<f32>, met: Met) -> vec3<f32> {
  let behind = twilight_sky(flat);
  let w = sunward(dir);
  let still = still_lit(dir);
  var shade = mix(twilight.shade_far.rgb, twilight.shade_near.rgb, w);
  shade = light_mix(shade, behind, DUSK_BEHIND) * DUSK_SHADE;
  shade = light_mix(shade, behind * 0.9, 1.0 - met.liquid);
  let toward = dot(dir, twilight.sun.xyz);
  let near = max(toward, 0.0);
  var full = mix(twilight.lit_far.rgb, twilight.lit_near.rgb, w);
  full = mix(full, twilight.mist_near.rgb, DUSK_MID * w);
  let halo = DUSK_HALO * pow(near, DUSK_POWER);
  full = light_mix(full, twilight.glow.rgb, halo);
  let gain = DUSK_GAIN.x + DUSK_GAIN.y * w
    + DUSK_GAIN.z * max(-toward, 0.0) + DUSK_GAIN.w * pow(near, 8.0);
  return light_mix(shade, full,
    clamp(gain * met.sunlit * still, 0.0, 1.0));
}

// The colour of the rain along a ray.
fn veil_tone(dir: vec3<f32>, met: Met) -> vec3<f32> {
  let flat = level_way(dir);
  let weight = shower.dusk.w
    * (0.3 + 0.7 * max(flat.x * sign(shower.sun.x), 0.0));
  let behind = mix(shower.horizon.rgb, shower.dusk.rgb, weight);
  var c = day_veil(dir, behind, met);
  let level = twilight.zenith.w;
  var sky = behind;
  if (level > 0.0) {
    c = mix(c, dusk_veil(dir, flat, met), level);
    sky = mix(behind, twilight_sky(flat), level);
  }
  let pale = PALE_SHARE * shower.view.z
    * smoothstep(PALE_START, PALE_END, met.distance);
  c = mix(c, sky, pale);
  return mix(c, FLASH_TONE, FLASH_VEIL * met.flashed);
}

// A direction laid flat onto the horizon.
fn level_way(dir: vec3<f32>) -> vec3<f32> {
  let long = max(length(dir.xz), 0.000001);
  return vec3<f32>(dir.x / long, 0.0, dir.z / long);
}

// The colours of a bow over its width, `u` from violet, 0, to red, 1.
fn bow_band(u: f32) -> vec3<f32> {
  let off = (vec3<f32>(u) - BOW_PLACE) / BOW_REACH;
  let t = max(vec3<f32>(1.0) - off * off, vec3<f32>(0.0));
  let r = (u - 0.10) / 0.20;
  let again = max(1.0 - r * r, 0.0);
  let c = t * t + vec3<f32>(VIOLET_RED * again * again, 0.0, 0.0);
  let most = max(c.x, max(c.y, c.z));
  return mix(c, vec3<f32>(most), WHITEN);
}

// The light of both bows for white sunlight, and in the last lane the share
// of what is behind that they hide. `along` is the cosine of the angle to
// the point opposite the sun.
fn bow_light(along: f32) -> vec4<f32> {
  let first = (FIRST_VIOLET - along) / (FIRST_VIOLET - FIRST_RED);
  let second = (along - SECOND_VIOLET) / (SECOND_RED - SECOND_VIOLET);
  let c = FIRST_SHARE * bow_band(first) + SECOND_SHARE * bow_band(second);
  let inside = smoothstep(FIRST_RED, FIRST_VIOLET, along)
    * (1.0 - smoothstep(INNER_START, INNER_END, along));
  let between = smoothstep(SECOND_RED, SECOND_RED + 0.02, along)
    * (1.0 - smoothstep(FIRST_RED - 0.02, FIRST_RED, along));
  let hide = BOW_COVER * max(c.x, max(c.y, c.z)) + DARK_SHARE * between;
  return vec4<f32>(c + vec3<f32>(INNER_SHARE * inside), hide);
}

// How strong the bow is: sunlit water, a sky that is not shut, and little of
// it before land close by. `end` is the distance of the land.
fn bow_share(met: Met, ground: f32, end: f32) -> f32 {
  let water = (1.0 - exp(-met.thick * met.liquid)) * met.sunlit;
  let open = 1.0 - shower.levels.x;
  let far = smoothstep(BOW_START, BOW_END, end * ground);
  return min(water * open / FULL_RAIN, 1.0) * shower.shine.w
    * mix(BOW_NEAR, 1.0, far);
}

// The rain and the bow before what is `end` blocks away: the colour, with
// its share in it already, and that share.
fn rain_before(dir: vec3<f32>, ground: f32, end: f32) -> vec4<f32> {
  let met = rain_met(dir, ground, end);
  if (met.thick <= 0.0) {
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
  }
  var share = 0.0;
  var colour = vec3<f32>(0.0);
  if (met.veil > 0.0) {
    share = 1.0 - exp(-met.veil * curtains(dir, met));
    colour = veil_tone(dir, met) * share;
  }
  let along = -dot(dir, shower.sun.xyz);
  if (along > SECOND_VIOLET && shower.shine.w > 0.0) {
    let bow = bow_light(along);
    let strong = bow_share(met, ground, end);
    let left = 1.0 - bow.w * strong;
    colour = colour * left + bow.rgb * shower.shine.rgb * strong;
    share = 1.0 - (1.0 - share) * left;
  }
  return vec4<f32>(colour, share);
}
```

## 10. The eighteen points of the critic

| Point                             | Answer                 | Where    |
|-----------------------------------|------------------------|----------|
| 1 towers at their true height     | done                   | 2.5      |
| 2 rain, undersides mixed as light | done, with more rose   | 3.2, 3.4 |
| 3 hot sun that sinks into the sea | done, rim in the glow  | 2.4      |
| 4 far land melts into the rain    | done, clouds as well   | 2.7, 3.4 |
| 5 rain ends at the sea            | done, deeper far off   | 3.4      |
| 6 water and air ask for sky light | done                   | 2.7      |
| 7 the shared text split           | done, names looked up  | 8.2, 9   |
| 8 calm terraces                   | done, a bit stronger   | 2.5      |
| 9 no bow without sun or near by   | done                   | 4        |
| 10 a whole bow one really meets   | done, more than asked  | 4, 5.2   |
| 11 rain from over the clouds      | done                   | 3.4      |
| 12 the weather rule off           | done                   | 5.3      |
| 13 few gaps in a storm            | done                   | 3.3, 5.2 |
| 14 `weather rain` shows it        | done, depth 0.20       | 5.6      |
| 15 no stars in the curtains       | done                   | 3.3      |
| 16 grey water under a shut sky    | done                   | 2.7      |
| 17 costs, the map while loading   | written, not measured  | 6, 8.8   |
| 18 lilac snow                     | 0.65 out, for the lead | 3.3      |

Where this goes further than asked. Point 8: tops close by take 0.75 of the
slope and sides 0.40, since with 0.60 and 0 a wire grid still stood on near
clouds at tick 12,800. Point 5: a floor at 63 everywhere left the far veils
hanging over the hills. Point 10: the last thin rain covers all the land and
not only what is left of the showers, or it gave half an arch in a quarter of
the tries; now it does in nine of ten. Point 14: 0.20 and not 0.30 for the
depth at the player, or in more than half of all places the sky would have
shut. Point 1 and Fast: the flat clouds had no dark underside in rain in
either design; they have one now.

## 11. What is not known

- No frame of the game has been drawn and no time measured. All pictures come
  from the Python tool with its invented land and the colours of the plains.
  At its height the twilight is the same in every biome.
- No WGSL compiler has seen the texts, and the snippets of 8.4 to 8.7 and of
  the beginning of section 9 were not run at all.
- Only stills were looked at. Shafts read whole cells, so faint streaks show
  near the sun, which read as high thin cloud; they may crawl while the
  player moves.
- The game's water is see-through and the tool's is not. The share by which
  its alpha goes up is a guess.
- Walls do not turn toward the light: a west wall is as bright as an east
  one, since the shade is baked into the mesh. Clouds are not in the water.
- In single precision a cell may now and then be one block higher or lower on
  the GPU than on the processor, since heights are rounded.
- How often a bow comes counts neither hills nor where the player looks.
