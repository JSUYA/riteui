# 오픈 시네마에서 사용한 작품

[English](ASSETS.md) · **한국어**

이 데모는 공개 영화의 짧은 발췌 영상과 이미지를 모은 독립 예제입니다. 원작자와 제작사가 이 앱을 후원한다는 뜻은 없습니다. 각 파일은 아래 원작의 라이선스를 따릅니다. 코드의 라이선스와 구분해서 이 문서를 함께 배포해 주세요. 한국어 소개는 각 작품의 설정을 바탕으로 새로 썼습니다. 오픈 시네마 워드마크, 프로필 그림, 조작 아이콘은 이 데모에서 직접 그린 SVG입니다. 영화 로고, 서비스 로고, 음원은 포함하지 않습니다.

## 재생 영상

4편 모두 영상 전용 트랙에서 28초씩 발췌해 H.264, 24fps, 폭 960px로 변환했습니다. 배너와 플레이어의 크기에 맞춰 표시 영역과 비율을 조절합니다. 오디오, 자막, 원작 전체는 포함하지 않았습니다. 클립과 아래에서 파생한 스틸컷은 [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)으로 제공합니다.

| 파일 | 작품과 권리 표시 | 가져온 위치와 변경 내용 |
| --- | --- | --- |
| `film/sintel.mp4`, `art/dragon.jpg` | [Sintel](https://durian.blender.org/sharing/) · © copyright Blender Foundation \| durian.blender.org | [Shaka Demo 영상 트랙](https://storage.googleapis.com/shaka-demo-assets/sintel/dash.mpd) 중 `v-0720p-2500k-libx264.mp4`의 171초부터 발췌. 별도 스틸은 199초 지점입니다. |
| `film/steel.mp4` | [Tears of Steel](https://mango.blender.org/sharing/) · (CC) Blender Foundation \| mango.blender.org | [Unified Streaming 영상 트랙](https://demo.unified-streaming.com/k8s/features/stable/video/tears-of-steel/tears-of-steel.ism/.mpd) 중 `video_eng=2200000`의 456초부터 발췌. 상단 56픽셀의 인코딩 테스트 표시를 잘랐습니다. |
| `film/bunny.ts`, `film/bunny.m3u8`, `art/live.jpg` | [Big Buck Bunny](https://peach.blender.org/about/) · (c) copyright 2008, Blender Foundation / www.bigbuckbunny.org | [DASH-IF 테스트 영상](https://dash.akamaized.net/dash264/TestCases/1c/qualcomm/1/MultiRate.mpd) 중 `BBB_720_2M_video`의 50초부터 발췌. HLS VOD와 로컬 라이브 재송출에 같은 바이트를 사용합니다. 스틸은 62초 지점입니다. |
| `film/koro.mp4`, `art/caminandes-3.jpg`, `art/llamigos.jpg` | [Caminandes 3 · Llamigos](https://studio.blender.org/projects/caminandes-3/pages/credits/) · © 2016 Blender Foundation / caminandes.com · Pablo Vazquez | [Wikimedia Commons 파일 정보 및 라이선스](https://commons.wikimedia.org/wiki/File:Caminandes_3_-_Llamigos_-_Blender_Animated_Short.webm) · [DASH](https://upload.wikimedia.org/wikipedia/commons/transcoded/a/ab/Caminandes_3_-_Llamigos_-_Blender_Animated_Short.webm/Caminandes_3_-_Llamigos_-_Blender_Animated_Short.webm.3x1080p.vp9.fmp4.mpd) 영상 트랙 3의 6번째 조각부터 발췌. 같은 소스에서 발췌 시작 지점 기준 7.25초와 34.45초의 스틸을 사용했습니다. |

## 작품 이미지

[Blender Studio의 재사용 지침](https://studio.blender.org/remixing/)과 작품별 표기를 따랐습니다. 원작 이미지에서 로고를 제외한 배경 그림을 가져와 JPEG로 저장하고 일부는 축소했습니다. 화면의 한국어 제목과 그라데이션은 앱에서 따로 그립니다. 아래 파일은 모두 `assets/art`에 있습니다.

| 파일 | 원본 그림 | 권리 표시와 조건 |
| --- | --- | --- |
| `sintel.jpg` | [Sintel](https://studio.blender.org/files/public/header/project/c0/91/c091f1c8d6aacd18e0285989b69587d3.png) | © copyright Blender Foundation \| durian.blender.org · [작품 지침](https://durian.blender.org/sharing/) · [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| `tears-of-steel.jpg` | [Tears of Steel](https://studio.blender.org/files/public/header/project/ff/67/ff6786ca1342e226ffb64ddbf6a31e52.png) | (CC) Blender Foundation \| mango.blender.org · [작품 지침](https://mango.blender.org/sharing/) · [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| `big-buck-bunny.jpg` | [Big Buck Bunny](https://studio.blender.org/files/public/header/project/85/26/8526e0d9b7829daaf03a650174bebd15.png) | (c) copyright 2008, Blender Foundation / www.bigbuckbunny.org · [작품 지침](https://peach.blender.org/about/) · [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| `caminandes-2.jpg` | [Caminandes · Gran Dillama](https://commons.wikimedia.org/wiki/File:Caminandes,_Gran_Dillama_-_Blender_Foundation.webm) | © 2013 Blender Foundation / caminandes.com · Wikimedia Commons가 제공하는 960px 포스터를 그대로 사용했습니다. 이 이미지와 이미지의 변형에는 [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)이 적용됩니다. |
| `spring.jpg` | [Spring](https://studio.blender.org/files/public/header/project/e5/0f/e50f13c31a485f3a05d4983f1b4ab7ee.png) | © Blender Foundation \| cloud.blender.org/spring · [작품 지침](https://studio.blender.org/projects/spring/pages/about/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| `sprite-fright.jpg` | [Sprite Fright](https://studio.blender.org/files/public/header/project/ff/3d/ff3d8a8048e767cbc92d6489404924b2.jpg) | (CC) Blender Foundation \| studio.blender.org · [작품 지침](https://studio.blender.org/projects/sprite-fright/pages/about/) · [CC BY 1.0](https://creativecommons.org/licenses/by/1.0/) |
| `wing-it.jpg` | [Wing It!](https://studio.blender.org/files/public/header/project/1c/60/1c60961bd2b161e546343de8022b05c9.jpg) | (CC) Blender Foundation \| studio.blender.org · [작품 지침](https://studio.blender.org/projects/wing-it/pages/licensing/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| `coffee-run.jpg` | [Coffee Run](https://studio.blender.org/files/public/header/project/7a/43/7a43fa6b0bc44e62f1cbb21473800e07.png) | (CC) Blender Foundation \| studio.blender.org · [작품 지침](https://studio.blender.org/projects/coffee-run/pages/licensing/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
