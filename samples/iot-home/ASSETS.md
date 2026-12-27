# Homi artwork

**English** · [한국어](ASSETS.ko.md)

The [original glass background](assets/glass.svg) created with Astra contains the window frame, reflections, and panel outlines. The runtime draws a single 960×640 [JPEG](assets/glass.jpg) of that artwork. RiteUI draws the translucent fills, borders, labels, thermometer, and charts. The [icons](assets/icons/), appliances, and [assistant orb](assets/orb.svg) are separate SVGs.

The room photos were generated with ImageGen using the prompts below. Each image was scaled proportionally to 1076 px wide and cropped to its central 640 px vertically before saving as JPEG. This matches the area shown on the 1920×1280 home screen. The app scales the photo to fill a larger area only in the expanded view. No reference artwork ships with the sample.

## SVG icons

The [43 standard icons](assets/icons/) and 12 appliance and assistant illustrations use SVG shapes. In [kit.rs](src/ui/kit.rs), `icon` tints monochrome SVGs according to state. `picture` preserves appliance colors and gradients. Only the glass background and room photos use JPEG.

A slash appears on the Wi-Fi icon when a device disconnects. The notification dot disappears when the last device reconnects. The lock over a room photo shows the current state, while the button in the detail view shows the action it will perform. During voice input, the microphone becomes a stop icon.

## Lottie animations

The 20 JSON files in [motion/](assets/motion/) use shapes and keyframes drawn for these icons. They contain no external URLs or bitmaps. [motion.rs](src/ui/motion.rs) tints white icons to match the selected menu and device state.

| File | Playback |
| --- | --- |
| `home`, `grid`, `bolt`, `mic`, `bell` | Play once when the corresponding menu is selected. |
| `sun`, `movie`, `moon`, `away`, `weather` | Play once when a mode is selected or the weather indicator appears. |
| Eight `d-*.json` files | Play once when a powered device's icon appears. Devices that are off or disconnected use a static SVG. |
| [progress.json](assets/motion/progress.json) | Rotates at 12 fps in a 44×44 area while cleaning or washing is underway. |
| [listening.json](assets/motion/listening.json) | Shows a waveform over the assistant orb for 1.2 seconds. Canceling listening removes it immediately. |

## [Living room · living.jpg](assets/rooms/living.jpg)

Generate a cinematic photorealistic high-end interior photograph for a home automation app. Single full bleed photograph, 3:2 landscape horizontal. Straight-on architectural product photo looking directly at a contemporary designer living room, perfectly level camera with no tilt. The top 57% is mostly EMPTY negative space: uninterrupted smooth matte dark navy blue wall with a subtle soft cool cyan lighting wash near the left and subtle amber warmth on the far right. No artwork, panels, screen or any object on the central wall. A beautiful rich tangerine orange, burnt saffron velvet three-seat sofa spans 82% of the width across the lower third, the full silhouette of its low arms and plump cushions visible, tailored, with two plush deep indigo blue throw pillows and a small orange cushion. Top edge of sofa at 60% of height, its feet near 94%. At the far right, a lit warm amber table lamp with a cylindrical shade on a slim dark wooden side table. Three fine brass pendant cables and small illuminated golden orb bulbs hang from the upper right edge at different heights. Slivers of lush dark green plant leaves on the far left, low walnut coffee table with a small potted plant and a few books cut off by the bottom edge. Moody evening lighting, natural soft shadows, luxurious believable editorial detail and dark walls, subtle light on the textured fabric, sophisticated saturated contrast in navy and orange. Keep center and upper wall completely free. No windows, text, people, graphics, watermark, dashboard, UI, floating icons, borders or typography.

## [Bedroom · bedroom.jpg](assets/rooms/bedroom.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A sumptuous quiet master bedroom. In the bottom 43% of frame a broad low platform bed with a minimalist walnut headboard, beautifully styled dark navy and soft warm ivory bedding and plush pillows, a burnt-orange velvet folded blanket. Round gold pendant lights to both sides. A slim white cylindrical modern air purifier stands on the floor at right. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.

## [Utility room · utility.jpg](assets/rooms/utility.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A luxury contemporary laundry room, with two metallic graphite front-loading washer and dryer machines side by side against the bottom of the wall under a single long pale oak countertop. Woven baskets, neatly folded orange and cream towels and a small trailing houseplant on the far end of the counter. Slim dark oak cupboards on the left edge, amber strip lighting. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.

## [Entryway · entry.jpg](assets/rooms/entry.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A premium modern home entrance foyer looking straight toward a dark wood front door with a vertical matte black electronic smart lock and silver keypad on the far left third. A tiny home security camera high in the far right corner. An elegant, low, camel leather bench with a wooden shelf and boots in the bottom right, a large ceramic indoor planter with thin leaves, brass lighting. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.
