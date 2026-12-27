# Homi 그래픽

[English](ASSETS.md) · **한국어**

Astra로 만든 [유리 배경 원본](assets/glass.svg)에는 창틀과 반사광, 패널의 테두리가 들어 있습니다. 런타임은 이 그림을 960×640으로 변환한 [JPEG](assets/glass.jpg)를 한 장 그립니다. 버튼과 카드의 반투명 채움, 테두리, 텍스트, 온도계, 차트는 RiteUI에서 그립니다. [아이콘](assets/icons/), 가전 그림과 [비서의 구체](assets/orb.svg)는 별도 SVG입니다.

방 사진은 내장 ImageGen으로 아래 프롬프트를 사용해 생성했습니다. 각 사진을 폭 1076px로 비율에 맞게 축소한 뒤 세로 중앙의 640px을 JPEG로 저장했습니다. 이 크기는 1920×1280 홈 화면에 표시되는 영역과 같습니다. 방을 확대할 때만 사진을 큰 영역에 맞춰 채웁니다. 참고 시안의 이미지는 포함하지 않았습니다.

## SVG 아이콘

[기본 아이콘 43개](assets/icons/)와 가전·비서 그림 12개는 SVG 도형으로 그렸습니다. [kit.rs](src/ui/kit.rs)의 `icon`은 단색 SVG에 상태별 색을 입히고, `picture`는 가전 그림의 원래 색과 그라데이션을 유지합니다. JPEG는 유리 배경과 방 사진에만 씁니다.

연결이 끊어지면 Wi-Fi에 사선이 나타나며, 마지막 기기가 다시 연결되면 알림점이 사라집니다. 방 사진 위 자물쇠는 현재 잠금 상태를, 상세 화면의 버튼은 누르면 실행할 동작을 표시합니다. 음성 입력 중에는 마이크 대신 정지 아이콘을 표시합니다.

## Lottie 애니메이션

[motion/](assets/motion/)의 JSON 20개는 이 샘플의 아이콘에 맞춰 도형과 키프레임으로 작성했습니다. 외부 URL이나 비트맵을 포함하지 않습니다. 흰색으로 그린 아이콘은 [motion.rs](src/ui/motion.rs)에서 메뉴와 기기 상태에 맞게 색을 입힙니다.

| 파일 | 재생 조건 |
| --- | --- |
| `home`, `grid`, `bolt`, `mic`, `bell` | 해당 메뉴를 선택하면 한 번 재생합니다. |
| `sun`, `movie`, `moon`, `away`, `weather` | 모드를 선택하거나 날씨 표시가 나타나면 한 번 재생합니다. |
| `d-*.json` 8개 | 전원이 켜진 기기의 아이콘이 나타나면 한 번 재생합니다. 전원이 꺼지거나 연결이 끊기면 정적 SVG를 표시합니다. |
| [progress.json](assets/motion/progress.json) | 청소와 세탁이 진행되는 동안 44×44 크기에서 초당 12프레임으로 회전합니다. |
| [listening.json](assets/motion/listening.json) | 1.2초 동안 비서의 구체 위에 파형을 표시합니다. 듣기를 취소하면 즉시 제거합니다. |

## [거실 · living.jpg](assets/rooms/living.jpg)

Generate a cinematic photorealistic high-end interior photograph for a home automation app. Single full bleed photograph, 3:2 landscape horizontal. Straight-on architectural product photo looking directly at a contemporary designer living room, perfectly level camera with no tilt. The top 57% is mostly EMPTY negative space: uninterrupted smooth matte dark navy blue wall with a subtle soft cool cyan lighting wash near the left and subtle amber warmth on the far right. No artwork, panels, screen or any object on the central wall. A beautiful rich tangerine orange, burnt saffron velvet three-seat sofa spans 82% of the width across the lower third, the full silhouette of its low arms and plump cushions visible, tailored, with two plush deep indigo blue throw pillows and a small orange cushion. Top edge of sofa at 60% of height, its feet near 94%. At the far right, a lit warm amber table lamp with a cylindrical shade on a slim dark wooden side table. Three fine brass pendant cables and small illuminated golden orb bulbs hang from the upper right edge at different heights. Slivers of lush dark green plant leaves on the far left, low walnut coffee table with a small potted plant and a few books cut off by the bottom edge. Moody evening lighting, natural soft shadows, luxurious believable editorial detail and dark walls, subtle light on the textured fabric, sophisticated saturated contrast in navy and orange. Keep center and upper wall completely free. No windows, text, people, graphics, watermark, dashboard, UI, floating icons, borders or typography.

## [침실 · bedroom.jpg](assets/rooms/bedroom.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A sumptuous quiet master bedroom. In the bottom 43% of frame a broad low platform bed with a minimalist walnut headboard, beautifully styled dark navy and soft warm ivory bedding and plush pillows, a burnt-orange velvet folded blanket. Round gold pendant lights to both sides. A slim white cylindrical modern air purifier stands on the floor at right. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.

## [다용도실 · utility.jpg](assets/rooms/utility.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A luxury contemporary laundry room, with two metallic graphite front-loading washer and dryer machines side by side against the bottom of the wall under a single long pale oak countertop. Woven baskets, neatly folded orange and cream towels and a small trailing houseplant on the far end of the counter. Slim dark oak cupboards on the left edge, amber strip lighting. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.

## [현관 · entry.jpg](assets/rooms/entry.jpg)

Editorial architectural interior photograph, wide 3:2 landscape. A premium modern home entrance foyer looking straight toward a dark wood front door with a vertical matte black electronic smart lock and silver keypad on the far left third. A tiny home security camera high in the far right corner. An elegant, low, camel leather bench with a wooden shelf and boots in the bottom right, a large ceramic indoor planter with thin leaves, brass lighting. Photorealistic moody evening. Contemporary Korean designer home, immaculate luxurious textures. Camera strictly level, straight on. Leave the central section of the upper half completely empty as pure matte midnight navy wall with gentle cyan blue wash from left and subtle amber bounce at extreme right. Keep furniture low. Beautiful dark blue shadows with a warm pool of light on the right from a designer lamp. No wall art, windows or decorations at center, no people, no text, no branding, no interface, no graphics, no panels or overlay. One full bleed photo.
