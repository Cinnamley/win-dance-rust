---
name: window-dance
description: Dựng và kiểm tra map Window Dance Rust cho một bản thu mới. Dùng khi cần chuyển động kiểu Still Shining, bay xuyên mép, đổi cạnh ngoài màn hình, timeline độc lập, đổi kích thước từng khung, tách và ghép từng nhóm, căn nhịp trống, căn lời từng từ, chỉnh BPM, offset hoặc hiệu ứng fullscreen. Dùng cả khi chọn, tạo PNG, gắn assetClass, đổi màu và đồng bộ deco theo nhạc.
---

# Window Dance · Biên đạo độc lập cho từng cửa sổ

## Bắt đầu bằng một cảnh thật

Khi tạo map, mở [chart Still Shining](assets/still-shining/chart.json) và nghe đoạn tương ứng trong [shining.ogg](assets/still-shining/shining.ogg) nếu môi trường phát được. Map đi kèm đủ nhạc, icon và 11 PNG. Có thể mở đường dẫn chart bằng player hoặc sao chép cả thư mục sang một thư mục map trống. Không sửa bản mẫu.

1. Chạy hai lệnh dưới để xem cách nền xuất hiện và cách tách cụm. Đối chiếu với [bài tập asset](references/assets.md) và [định dạng map](references/map.md). Khi làm việc ngoài repo, đặt `$wd` bằng đường dẫn thư mục chứa SKILL.md.
2. Chọn ít nhất một cảnh phù hợp với âm nhạc đích. Ghi rõ dấu hiệu âm thanh, khung nào chuyển động, ảnh thuộc room nào, lúc vào và lúc ra. Lấy nguyên tắc phối hợp từ mẫu rồi đo mốc cho bài mới.
3. Khi dựng map mới, chủ động dùng ảnh mẫu phù hợp, PNG của người dùng hoặc tạo họa tiết riêng. Dùng `scripts/new_map.py --art generate` để có lưới ngay trong bản nháp, `--art reference` để dùng ảnh mẫu, hoặc `scripts/deco.py` để thêm từng lớp vào chart của phrase.py. Thay lưới mở đầu theo bài. Nếu người dùng muốn map chỉ có cửa sổ, chọn `--art none`.
4. Giao thư mục map chạy độc lập có OGG, chart và PNG thực sự được gọi. Kiểm tra trên player nếu có. Giữ nguyên map khác, engine, bản thu và maps/default.txt trừ khi có yêu cầu sửa. Chỉ biên đạo cửa sổ của trình phát.

```powershell
$wd = ".agents/skills/window-dance"
python -B "$wd/scripts/study.py" --bars 2 3 --art
python -B "$wd/scripts/study.py" --bars 34 36
```

## Khi Cin yêu cầu tách hình và ghép mảnh

Đọc [thư viện trigger Still Shining](references/Still-Shining-Triggers.md) và JSON 04, 06 trước khi lập map. Phân biệt ghép nội dung với chồng khung. Cho các cửa sổ nhìn các phần khác nhau của cùng room, phối hợp vị trí desktop, viewport, zoom, scale, cạnh neo và chuyển quyền hiển thị. Không ép các mảnh về cùng kích thước trước khi nối nếu đang mở rộng từng dải. Giữ các lệnh trùng phách theo đúng thứ tự. Dùng chart trực tiếp cho nhóm trigger phức tạp.

## Đọc chuyển động trong Still Shining

Mở `assets/still-shining/chart.json` trong skill. Bản mẫu chạy 180 BPM, 8 phách mỗi ô, offset 0. Ký hiệu 35.1¾ bên dưới nghĩa là ô 35, phách 1,75. Các mốc là thời điểm bắt đầu lệnh.

| Ô và phách | Cách các khung phối hợp |
|---|---|
| 34.8 | Đặt khung 4–7 trùng tâm tại [20,70]. Người xem thấy một cụm. |
| 35.1¾ → 35.4 | Lần lượt bung ở 1,75 / 2,5 / 3,25 / 4. Đích xen kẽ [35,30], [50,70], [65,30], [80,70]. Mỗi lượt dài 1 phách nên hai lượt kề nhau chồng ¼ phách. Khung cuối dùng ShakePer. |
| 35.5 → 35.7¼ | Lần lượt đưa Y về 50, giữ khoảng cách ngang. |
| 36.1 → 36.3¼ | Vào Ellipse lệch pha quanh [50,50]. |
| 36.7 → 36.8 | Cả bốn cùng Move về giữa trong một phách. Điểm nhấn là lúc chạm nhau ở phách 8. |

Ở 180 BPM, ¾ phách bằng 250 ms. Chỉ dùng lại nhịp lệch này khi nghe thấy nhóm nhấn tương ứng. Đối chiếu thêm đoạn đổi vai ở ô 19 và cách dựng lời trong `maps/all-the-time/rebuild.py` nếu có repo. Phân tích riêng các lớp Move, Resize, HideWindow, ReorderWindows, chữ và FX, kể cả sự kiện được gọi qua tag. Ghi lại khung nào dẫn, khung nào đáp, lúc bung, lúc dừng và lúc nhập.

## Lập mốc theo bản thu đích

1. Nghe đúng bản phối. Đo thời lượng, phách đầu, số phách mỗi ô và BPM. Nếu N khoảng phách kéo dài Δt giây thì BPM = 60 × N / Δt. Kiểm tra ít nhất đầu, giữa và cuối bằng transient rõ. Giữ bản gốc khi chuyển sang OGG Vorbis, đo lại trên OGG thực sự phát.
2. Ghi bảng mốc theo giây gồm đầu câu, kick/snare, khoảng nghỉ, điểm rơi, bắt đầu từng từ và kết thúc giọng. Khi có stem trống và vocal, giữ chung mốc 0 với bản mix. Không cắt khoảng lặng độc lập. Không cần tách stem nếu nghe rõ bản mix.
3. Đặt `offsetMs` bằng thời gian phách 1 ô 1 tính từ đầu file, đơn vị ms. Với thời điểm t giây, tính b = (t − offsetMs/1000) × BPM/60, bar = floor(b/meter)+1, beat = b % meter + 1. Giữ phách lẻ. Nếu giọng vào trước phách đầu, dời gốc lùi nguyên ô và tính lại mọi mốc. Engine cộng offset một lần.
4. Nếu mọi điểm cùng lệch một lượng, sửa offset. Nếu độ lệch tăng dần, đo lại BPM và số khoảng phách. Nếu tempo thay đổi, giữ một BPM làm hệ tọa độ của engine và chuyển từng mốc giây thực sang phách lẻ. Không ép giọng hát vào lưới trống.

## Dùng cả không gian ngoài màn hình

0–100 là phần nhìn thấy theo mỗi trục. Cho phép tâm và cả khung đi ra ngoài. Không ép tọa độ vào 0–100, không tự cộng lề theo nửa kích thước khung, không thu nhỏ khung để tránh mép. Y tăng từ dưới lên. Dùng mép màn hình như điểm cắt cảnh. Đặt mốc theo lúc viền đầu tiên xuất hiện hoặc viền cuối cùng biến mất nếu đó là điểm nhấn.

Đọc thêm Still Shining ô 42–45. Đối chiếu chuyển động, kích thước và trạng thái hiện của từng y cùng lúc.

- Ô 43 phách 7–8, hai tâm tách nhẹ về X 45 và 55 rồi phóng tới X −50 và 150 trong hai phách. Ô 44 phách 1, khung 4 đi lên từ dưới khi hai khung kia vẫn đang rời cảnh.
- Ô 44 phách 3, hai khung đổi chỗ ngoài hình tại [25,150] và [75,−50]. Phách 4 chúng lao dọc ngược chiều nhau. Phách 6 chúng giật sang hai bên rồi nhập. Đổi vị trí tức thời khi đã khuất, tránh để lộ một bước nhảy giữa màn hình.
- Ô 45 phách 2,5–5, bốn khung chờ ở X −50 hoặc 150, Y 10 hoặc 90 rồi lần lượt ló vào bốn góc cách nhau nửa phách. Phách 6 chúng bật chéo ra ngoài. Phách 6,75 lệnh thu đã ngắt chuyển động trước khi nó kết thúc. Cho phép ngắt quỹ đạo có chủ đích theo nhạc.
- Dùng Move để đi hẳn ra, chờ hoặc đổi cạnh. Dùng Wrap cho cuộn liên tục như ô 42 phách 3. Giữ show=true khi cần tự xuất hiện lại. should_present bỏ vẽ khi khung nằm hoàn toàn ngoài hình nhưng engine vẫn tính chuyển động. Nếu đã HideWindow show=false thì phải bật lại.
- Chọn cảnh xuyên cạnh theo tiếng nhạc, không lặp một lần qua mép mỗi ô. Cho khung khác tiếp quản khi khung dẫn rời hình. Giữ nền fullscreen và lớp lời theo vai trò riêng. Kiểm tra đủ các pha trong hình, cắt mép, khuất và tái xuất. Chỉ sửa khi khung mất ngoài dự kiến, bật sai cạnh hoặc trễ mốc. Không dùng số lần vượt biên bằng 0 làm tiêu chí đạt.

## Viết timeline riêng cho từng cửa sổ

Đoạn ô 34–36 là ví dụ cho một nhóm. Đọc cả chuyển động song song của khung 1. Tại 35.8 khung 1 kéo rộng bằng [2,null]. 35.8¾, khung 4–7 thu nhỏ. 36.1 / 1¾ / 2½ / 3¼, chúng lần lượt mở lên [0.5,0.5]. Trong lúc đó khung 1 thu ở 36.3 và mở lại ở 36.4. Ô 37 khung 1 nhỏ dần qua nhiều nhấn trong khi các khung khác còn làm việc riêng.

- Trước khi viết event, lập bảng theo từng y gồm vai trò, mốc vào, hành trình, kích thước, lúc đổi vai, đối tác ghép và mốc ra. Ví dụ một khung đi dài theo bass, một khung đáp ngắn theo snare, khung thứ ba giữ nốt ngân qua ranh giới câu. Chỉ dùng vai trò có căn cứ trong bản thu.
- Cho phép các câu chồng lấn. Khi một nhạc cụ nghỉ, kết thúc riêng cửa sổ của nó. Giữ quỹ đạo, độ lớn và vận tốc của các cửa sổ đang tiếp diễn. Tránh vòng lặp chia cả bài thành các đoạn dùng chung start, launch, close, end cho mọi y. Đổi số lượng khung hoặc đảo chiều cùng một đội hình vẫn có thể tạo cảm giác lặp.
- Ghép cục bộ ngay tại tâm đích của khung nhận. Với mỗi khung thuộc nhóm, lùi giờ phát lệnh theo thời gian di chuyển riêng. Riêng khi chồng khung giống nhau, khớp vị trí, kích thước và kiểu viền ở điểm hẹn, kiểm tra đã chồng khít rồi ẩn khung phụ. Khung không tham gia tiếp tục chạy. Chỉ thu toàn bộ khi có điểm nghỉ hay kết thúc thật sự trong nhạc.
- Dựng riêng đường biến thiên chiều rộng và chiều cao. Dùng WindowResize kéo ngang khi giọng ngân, thu dọc khi ngắt, mở từ mép khi khung đáp xuất hiện. Ví dụ [0.84,null] chỉ đổi rộng, [null,0.52] chỉ đổi cao. Có thể bắt đầu Resize giữa một Move dài. Giữ size khi cần đọc lời. Tránh một size chung suốt bài hoặc cả nhóm phồng lên cùng một nhịp liên tục.
- Kiểm tra kích thước thực sau giới hạn của trình phát. Khung có viền tối thiểu 170 × 54 px trong display_rect, nên scale khác nhau vẫn có thể ra cùng kích thước. Dùng kích thước thật để tính lúc khung cắt qua mép.
- Kiểm tra từng y sau khi bung tag. Nếu các khung thường xuyên cùng vào, cùng đổi hướng, cùng về giữa hoặc cùng đổi size, đối chiếu lại với các lớp âm thanh và sửa những lần đồng bộ thiếu chủ đích. So sánh trạng thái trước, trong và sau điểm ghép. Đếm trigger không chứng minh được chuyển động độc lập.
- Bật `primaryBackdrop`. Chọn `smoothMoves:false` nếu cú bật cần giữ OutBack hoặc OutElastic. Khung 0 cố định toàn màn hình trong suốt, gán room 3 ngay từ đầu. Dành room 3 cho nền fullscreen, camera nền, flash và filter nền. Vật thể cục bộ dùng room của khung đích. Không resize khung 0 hoặc gán room 3 cho khung nhỏ. Giữ thanh tiêu đề thật trên khung nhảy. Chừa riêng một lớp lời không viền. Không sao chép nguyên routing của Still Shining.
- Dùng `tag` thường cho định nghĩa cục bộ và `Tag` hoa khi chạy TagAction. Chỉ tái dùng cụm chuyển động khi nhạc có câu tương ứng. Dọn hiệu ứng sau mỗi câu, tránh nháy toàn màn hình liên tục.

## Căn từng từ và ghép với nhảy

Dùng lời khớp bản thu, ưu tiên lời và timestamp Cin đưa. Đối chiếu từng đoạn remix, từ lặp, lấy hơi, ngân và hát sớm. Bỏ chỗ không nghe rõ. Nếu chỉ có timestamp từng dòng, nghe lại để đánh dấu đầu từng từ. Báo rõ các mốc ước lượng. Nhạc không lời thì bỏ lớp chữ.

Mỗi câu có id riêng. FloatingText hiện từ đầu ngay khi giọng vào. N−1 AdvanceText tiếp theo mở lần lượt các từ, thêm một AdvanceText khi dứt âm cuối để kết thúc. Giữ chữ trong lúc ngân. Không đổi tiêu đề trước giọng. Dùng dấu / để tách bước và giữ khoảng trắng sau dấu / khi cần. Nếu giọng vào sớm hơn kick, cho chữ hiện trước, khung đáp đúng kick. Không dùng một đồng hồ riêng chạy theo FPS.

## Tạo bản nháp và kiểm tra

Chạy `python .agents/skills/window-dance/scripts/phrase.py cues.json draft.json` với dữ liệu theo [mẫu](references/cues.json). Mẫu minh họa dùng thời gian giả định, hãy thay toàn bộ bằng mốc đã đo. Script tạo chart mới cho các đoạn tách–nhập và lời. Nó không tự nghe hay tự chép lời. Trong `tracks`, mỗi khóa 1–6 là một cửa sổ. Sắp mốc `t` theo giây tuyệt đối của bản thu. `xy` và `size` là đích, `move` và `resize` là thời lượng riêng tính bằng phách, mặc định 0. Đặt đủ xy và size trước khi hiện lần đầu. `front:true` đưa khung lên trước các khung nhảy. Để nguyên thuộc tính đang chạy bằng cách bỏ trường đó. Mẫu cho khung 1 và 2 bay xuyên hai cạnh rồi đổi trục ngoài hình. Dùng preset Move hoặc Wrap và chọn ease riêng từng mốc. Mẫu minh họa khung 1 và 2 nhập ở 6,83 giây trong khi khung 3 đi riêng từ 5,2 đến 9,2 giây. Chế độ phrases cũ chỉ để đọc dữ liệu cũ. Mỗi cặp trong words gồm thời gian và phần chữ cần thêm, kể cả khoảng trắng. Đặt lines rỗng cho nhạc không lời.

Đọc bản nháp, thêm các cảnh chuyển tiếp và điểm nhấn theo bài, rồi đặt chart.json cạnh bản nhạc trong thư mục map mới. Có thể dùng scripts/new_map.py để tạo khung map cơ bản thay thế. Nếu có DanceStudio.html, lặp A–B từ một ô trước đến một ô sau điểm nhập. Kiểm tra nhịp bằng tai, cả khi tắt R để tách chuyển động chart khỏi độ nảy thêm. Kiểm tra ở 1366×768 và 1920×1080 nếu có thể. Báo mốc nào đã nghe, đã xem, chỉ chạy timeline hoặc còn ước lượng.

## Check before playback

Use the existing player. Build with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1` if absent or after changing Rust. Map edits need only a restart.

```powershell
$started = Get-Date
$job = Start-Process .\bin\WindowDance.exe -ArgumentList '--test --map my-song' -WindowStyle Hidden -PassThru -Wait
if ($job.ExitCode -ne 0) { throw (Get-Content .\bin\map-error.txt -Raw) }
if ((Get-Item .\bin\standalone-test.txt).LastWriteTime -lt $started) { throw 'Stale report' }
Get-Content .\bin\standalone-test.txt
```

Confirm the intended title, BPM, meter, matching event totals and no unresolved tags on a new map. Check the final cue against the actual audio length. A timeline test does not prove visual quality or sync.

Audit room routing inside tags too. Verify fullscreen effects target room 3 in the starter layout, no smaller window ever displays room 3 and no resize disables the backdrop. Check captions for spoilers and paths for discontinuities. Sample the intro, busiest transition, vocals and outro in separate render checks. Report errors and observed FPS, and distinguish hidden tests from watching playback with sound.

For an isolated render check, run `--smoke --map my-song` with process environment `SS_HIDDEN_TEST=1` and `SS_REALTIME_TEST=1`. Optionally set `SS_SMOKE_START_BAR` to sample a later bar. This shifts the simulation only. Run sequentially because reports share a filename. Report tested sections and remaining limitations. For normal playback use `.\bin\WindowDance.exe --map my-song`. Escape exits, Space toggles pause, M toggles mute.
