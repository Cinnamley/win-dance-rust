---
name: window-dance
description: Dựng và kiểm tra map Window Dance Rust cho một bản thu mới. Dùng khi cần chuyển động kiểu Still Shining, tách và ghép cửa sổ, căn nhịp trống, căn lời từng từ, chỉnh BPM, offset hoặc hiệu ứng fullscreen.
---

# Window Dance · Tách, chuyển động, hợp lại

Làm từ gốc repo chứa `engine/src` và `maps`. Đọc [định dạng map](references/map.md) trước khi viết sự kiện. Tạo thư mục mới cho bài mới, giữ nguyên bản thu, map gốc, engine và `maps/default.txt` trừ khi Cin yêu cầu sửa. Chỉ biên đạo cửa sổ của trình phát.

## Đọc chuyển động trong Still Shining

Mở `maps/still-shining/chart.json`. Bản mẫu chạy 180 BPM, 8 phách mỗi ô, offset 0. Ký hiệu 35.1¾ bên dưới nghĩa là ô 35, phách 1,75. Các mốc là thời điểm bắt đầu lệnh.

| Ô và phách | Cách các khung phối hợp |
|---|---|
| 34.8 | Đặt khung 4–7 trùng tâm tại [20,70]. Người xem thấy một cụm. |
| 35.1¾ → 35.4 | Lần lượt bung ở 1,75 / 2,5 / 3,25 / 4. Đích xen kẽ [35,30], [50,70], [65,30], [80,70]. Mỗi lượt dài 1 phách nên hai lượt kề nhau chồng ¼ phách. Khung cuối dùng ShakePer. |
| 35.5 → 35.7¼ | Lần lượt đưa Y về 50, giữ khoảng cách ngang. |
| 36.1 → 36.3¼ | Vào Ellipse lệch pha quanh [50,50]. |
| 36.7 → 36.8 | Cả bốn cùng Move về giữa trong một phách. Điểm nhấn là lúc chạm nhau ở phách 8. |

Ở 180 BPM, ¾ phách bằng 250 ms. Chỉ dùng lại nhịp lệch này khi nghe thấy nhóm nhấn tương ứng. Đối chiếu thêm đoạn đổi vai ở ô 19 và cách dựng lời trong `maps/all-the-time/rebuild.py`. Phân tích riêng các lớp Move, Resize, HideWindow, ReorderWindows, chữ và FX, kể cả sự kiện được gọi qua tag. Ghi lại khung nào dẫn, khung nào đáp, lúc bung, lúc dừng và lúc nhập.

## Lập mốc theo bản thu đích

1. Nghe đúng bản phối. Đo thời lượng, phách đầu, số phách mỗi ô và BPM. Nếu N khoảng phách kéo dài Δt giây thì BPM = 60 × N / Δt. Kiểm tra ít nhất đầu, giữa và cuối bằng transient rõ. Giữ bản gốc khi chuyển sang OGG Vorbis, đo lại trên OGG thực sự phát.
2. Ghi bảng mốc theo giây gồm đầu câu, kick/snare, khoảng nghỉ, điểm rơi, bắt đầu từng từ và kết thúc giọng. Khi có stem trống và vocal, giữ chung mốc 0 với bản mix. Không cắt khoảng lặng độc lập. Không cần tách stem nếu nghe rõ bản mix.
3. Đặt `offsetMs` bằng thời gian phách 1 ô 1 tính từ đầu file, đơn vị ms. Với thời điểm t giây, tính b = (t − offsetMs/1000) × BPM/60, bar = floor(b/meter)+1, beat = b % meter + 1. Giữ phách lẻ. Nếu giọng vào trước phách đầu, dời gốc lùi nguyên ô và tính lại mọi mốc. Engine cộng offset một lần.
4. Nếu mọi điểm cùng lệch một lượng, sửa offset. Nếu độ lệch tăng dần, đo lại BPM và số khoảng phách. Nếu tempo thay đổi, giữ một BPM làm hệ tọa độ của engine và chuyển từng mốc giây thực sang phách lẻ. Không ép giọng hát vào lưới trống.

## Dựng cảnh mới

- Mở bằng một khung dẫn. Đặt khung phụ cùng tâm, kích thước và tiêu đề trước khi hiện. Cho khung dẫn đứng trên cùng. Lúc nhạc mở, bung từng khung theo tiếng đáp. Chọn 2 khung cho hỏi–đáp, 4 cho hợp âm dày. Dành khoảng trống cho lời. Đổi hướng hoặc đổi vai khi điệp khúc lặp.
- Đích phải chạm nhịp. Nếu muốn nhập ở b và di chuyển d phách, phát Move ở b−d. Tách lệch pha, nhập đồng thời. Đưa các khung về cùng kích thước, tâm và kiểu viền. Chờ đến khi đã chồng khít mới ẩn khung phụ, để lại khung dẫn. Tránh lộ một khung ở góc mặc định lúc khởi tạo. Dừng chuyển động tuần hoàn bằng Move khi vào đoạn nhập.
- Dùng quỹ đạo liền mạch, qua điểm trung gian bằng đường cong hoặc các Move Linear ngắn. Chỉ giảm tốc lúc đáp. Tránh giật, co giãn từng phách và lặp một đội hình cả bài. Đoạn nghỉ có thể chỉ giữ một khung đứng yên. Chừa thời gian thu cảnh trước khi hết nhạc.
- Bật `primaryBackdrop` và `smoothMoves`. Khung 0 cố định toàn màn hình trong suốt, gán room 3 ngay từ đầu. Chỉ room 3 nhận nền, camera, flash và filter. Không resize khung 0 hoặc gán room 3 cho khung nhỏ. Giữ thanh tiêu đề thật trên khung nhảy. Chừa riêng một lớp lời không viền. Không sao chép nguyên routing của Still Shining.
- Dùng `tag` thường cho định nghĩa cục bộ và `Tag` hoa khi chạy TagAction. Chỉ tái dùng cụm chuyển động khi nhạc có câu tương ứng. Dọn hiệu ứng sau mỗi câu, tránh nháy toàn màn hình liên tục.

## Căn từng từ và ghép với nhảy

Dùng lời khớp bản thu, ưu tiên lời và timestamp Cin đưa. Đối chiếu từng đoạn remix, từ lặp, lấy hơi, ngân và hát sớm. Bỏ chỗ không nghe rõ. Nếu chỉ có timestamp từng dòng, nghe lại để đánh dấu đầu từng từ. Báo rõ các mốc ước lượng. Nhạc không lời thì bỏ lớp chữ.

Mỗi câu có id riêng. FloatingText hiện từ đầu ngay khi giọng vào. N−1 AdvanceText tiếp theo mở lần lượt các từ, thêm một AdvanceText khi dứt âm cuối để kết thúc. Giữ chữ trong lúc ngân. Không đổi tiêu đề trước giọng. Dùng dấu / để tách bước và giữ khoảng trắng sau dấu / khi cần. Nếu giọng vào sớm hơn kick, cho chữ hiện trước, khung đáp đúng kick. Không dùng một đồng hồ riêng chạy theo FPS.

## Tạo bản nháp và kiểm tra

Chạy `python .agents/skills/window-dance/scripts/phrase.py cues.json draft.json` với dữ liệu theo [mẫu](references/cues.json). Mẫu minh họa dùng thời gian giả định, hãy thay toàn bộ bằng mốc đã đo. Script tạo chart mới cho các đoạn tách–nhập và lời. Nó không tự nghe hay tự chép lời. `split` là các mốc bắt đầu bung, `join` là lúc nhập xong, `travel` là thời gian mỗi chuyển động tính bằng phách. Các mốc khác tính bằng giây trừ offsetMs. Mỗi cặp trong words gồm thời gian và phần chữ cần thêm, kể cả khoảng trắng. Đặt lines rỗng cho nhạc không lời.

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

Audit room routing inside tags too. Verify every effect targets only room 3, no smaller window ever displays room 3 and no resize disables the backdrop. Check captions for spoilers and paths for discontinuities. Sample the intro, busiest transition, vocals and outro in separate render checks. Report errors and observed FPS, and distinguish hidden tests from watching playback with sound.

For an isolated render check, run `--smoke --map my-song` with process environment `SS_HIDDEN_TEST=1` and `SS_REALTIME_TEST=1`. Optionally set `SS_SMOKE_START_BAR` to sample a later bar. This shifts the simulation only. Run sequentially because reports share a filename. Report tested sections and remaining limitations. For normal playback use `.\bin\WindowDance.exe --map my-song`. Escape exits, Space toggles pause, M toggles mute.
