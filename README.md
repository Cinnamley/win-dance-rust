# Window Dance

Engine Rust cho Windows điều khiển tối đa 8 cửa sổ theo nhạc. Mỗi bài nằm trong một thư mục con của `maps`. Có thể đổi nhạc và sửa chuyển động mà không cần biên dịch lại.

## 0.4.0 alpha 6 · Still Shining

Chạy `WindowDance.exe --map still-shining`. Phím R bật chuyển động theo âm thanh, Space tạm dừng và Esc thoát. Có chớp sáng và cửa sổ di chuyển nhanh.

Still Shining tạm ẩn tiêu đề và lời Jizura khi mở bài. Nhấn **L** để bật lại trong phiên hiện tại. Đặt `hideJizuraText` thành `false` để bật mặc định. Cảnh báo mở đầu vẫn hiện.

Map giữ 3 cue tiêu đề mở đầu trong `maps/still-shining/chart.json` và không cần `chart.wdj`. Rust đọc thời gian phát, tạo mặt nạ chữ khi đổi cue và truyền tiến độ cùng nhịp vào shader. GPU xử lý hiệu ứng mỗi khung. Tốc độ trình bày phụ thuộc máy, tối đa 120 FPS theo vòng lặp hiện tại.

Lời Still Shining dùng đồng hồ âm thanh và mốc FloatingText / AdvanceText của map. Jizura tô âm tiết đang hát, giữ vị trí chia cửa sổ, gộp bản đổ bóng trùng và không vẽ lại lớp chữ cũ. Phím **L** bật tắt chữ. Cảnh báo đầu bài vẫn hiện.

Grid và Ribbon đi theo nền toàn màn hình ở phòng 1. Nền giữ tỷ lệ và cắt phần dư để phủ kín màn hình. Lời và vật thể giữ phòng gốc. Halo, Grain và Haze dùng kích thước theo Move.

Player đọc `color` riêng của sprite trước, rồi tới `decoColors[assetClass]` trong chart. Giá trị `palN` trỏ tới phần tử N trong `colorPalette` tính từ 0. Có thể dùng RRGGBB, RRGGBBAA hoặc `original` để giữ ảnh gốc. Màu của các lớp là lựa chọn mới cho player. Chart gốc không khai báo màu sprite. Hai mặt nạ tối Grain và Haze dùng kênh alpha khi đổi màu. Ball giữ nguyên màu PNG.

Dải xoắn dùng họa tiết lặp theo cả hai trục, xoay theo lệnh Move ở ô nhịp 11 và 55. Player dựng thêm Matrix, Embers, Diamonds, Blizzard, Snow, Confetti, ConfettiBurst, EyesSmall và NumbersAbovePulses phía sau chữ. Các hiệu ứng này do player tự diễn giải, đếm theo 8 phách của Still Shining. Khi bật trang trí, player xử lý 921 lệnh VFX sau khi mở rộng tag. Bản Lite và chế độ `--no-deco` giữ 903 lệnh.

Phím **D** bật tắt trang trí độc lập với lời. Chạy `WindowDance.exe --map still-shining --no-deco` để bỏ hẳn phần nạp PNG. Player chỉ dựng đối tượng có `assetClass` được hỗ trợ khi `decoLayer` bật. 13 đối tượng dùng chung 11 ảnh trong `deco/` hoặc cạnh chart. Bốn đối tượng chỉ có tên nhân vật và thiếu ảnh được bỏ qua. Studio không xem trước lớp này.

| assetClass | Cách dựng |
| --- | --- |
| Ball, Spark | Giữ đường bay, xoay và thu nhỏ theo Move |
| Grid, Ribbon | Lặp ô lưới và cuộn dải xoắn theo nhịp |
| Border, Wipe | Giữ viền trong khung và trượt hai lớp màu theo chart |
| CloudNear, CloudFar | Trôi hai tốc độ, phản chiếu ở mép |
| Halo, Grain, Haze | Giữ hình tròn, phối quầng sáng theo nhịp và hạt xoay |

Đây là cách diễn giải riêng của player cho Still Shining. Chuyển động tính theo thời gian nhạc từ khi lớp hiện. `--map-assets` chỉ bật việc tìm ảnh RandomImage trong thư mục assets của map. Ảnh được chỉ định mà thiếu sẽ không lấy ảnh cá nhân để thay thế.

Các nhóm trong `relativeTags` bắt đầu từ sự kiện sớm nhất của từng nhóm khi được gọi. Nhóm khác giữ độ trễ từ đầu chart.

Player đọc preset theo thứ tự ưu tiên sau, lấy tệp đầu tiên tìm thấy khi mở bài.

1. `chart.jizura.json` bên cạnh chart của bài.
2. `maps/default.jizura.json` dùng chung cho các bài.
3. `jizura.jizura.json` bên cạnh WindowDance.exe.

Các trường được đọc gồm `colors.accent` dạng #RRGGBB, `fx.motion`, `fx.chroma`, `trigger.bloomIntensity`, `amvCamera.beatImpact` và `aspect` (21:9 giảm chiều cao bố cục chữ). Âm thanh, lời, BPM và nhịp vào cue vẫn do map quyết định. Player không tự nhập media, tạo cue từ lời hay chạy toàn bộ Auto Director của Jizura.

| Nhóm | Kỹ thuật Rust |
| --- | --- |
| enter | assemble, slice, splitJoin |
| hold | still, shimmer, wave, pulse, breathe |
| exit | splitApart, dissolve, slice |
| treat | glow |
| fx | chroma |
| cam | push, orbitDrift |

Studio đánh dấu các kỹ thuật đã chuyển bằng chữ Rust. Khi mọi cue đều được hỗ trợ, chỉ cần xuất chart.json. Nếu có kỹ thuật khác, Studio xuất ZIP gồm cả chart.json và chart.wdj cho toàn bài, như Solace. Xóa WDJ cũ khi xóa hết cue. Studio vẫn dùng Canvas để xem thử nên hình ảnh có thể khác bản chạy thật. Các hiệu ứng mới là bản chuyển thể, chưa khớp từng pixel với Jizura.

Kiểm thử với `node --test studio/regression.test.cjs`, `cargo test --locked --release --lib --bin WindowDance` và `WindowDance.exe --test --map still-shining`. Kiểm thử dòng lệnh chạy không cần mở cửa sổ. Dùng bản chơi thật để đánh giá GPU, độ mượt và màu.

## 0.3.2 · Dance Studio và Audio Reactive

Xem [hướng dẫn sử dụng](HUONG-DAN.txt). Player vẫn build bằng build.ps1. Phím R hoặc --reactive bật phản ứng theo âm thanh. Studio là trình biên tập offline riêng, dùng WebAssembly biên dịch từ các module Rust của player.

Map Solace lưu dữ liệu Jizura trong ba phần `chart.wdj.part00` đến `chart.wdj.part02`. Lần đầu chạy `build.ps1`, script ghép các phần, kiểm tra SHA-256 và tạo `maps/solace/chart.wdj` nếu chưa có. Nếu dùng Cargo trực tiếp, chạy lệnh sau trong **cmd.exe** từ thư mục gốc trước khi chơi Solace.

```bat
cd maps\solace
if not exist chart.wdj copy /b chart.wdj.part00+chart.wdj.part01+chart.wdj.part02 chart.wdj
cd ..\..
```

Khi đóng gói Solace, giữ `chart.wdj` cạnh `chart.json` và bỏ ba tệp `.part*`. Khi xóa hết cue Jizura, xóa cả `chart.wdj` cũ. Script bỏ qua bước ghép nếu chart không còn cue.

Build Studio từ thư mục gốc bằng Rust và Python 3.

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path studio/Cargo.toml --locked --release --target wasm32-unknown-unknown
python studio/bundle.py
```

Mở bin/DanceStudio.html. Khi đóng gói, đặt HTML và WindowDance.exe cạnh thư mục maps. Kiểm tra ba dải tần bằng cargo test --bin WindowDance separates_bands_and_releases trên Windows.

## Chạy ALL THE TIME

Sau khi clone repo, mở PowerShell ở thư mục dự án trên Windows đã cài Rust và Cargo. Lần đầu cần tải các thư viện trước khi chạy script build ngoại tuyến.

```powershell
cargo fetch --locked
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
.\bin\WindowDance.exe --map all-the-time
```

Map [ALL THE TIME của Femtanyl](https://femtanyl.bandcamp.com/track/all-the-time) chạy ở 184 BPM. Lời tiếng Anh hiện theo từng từ. Hai đoạn drop bắt đầu ở khoảng 0:29 và 1:11, đoạn cuối ở 2:24. Có chuyển động nhanh, chớp màu và glitch. Nhấn **Esc** để thoát.

File `chart.json` đã sẵn sàng để chơi. Khi chỉnh map, sửa `maps/all-the-time/rebuild.py` rồi chạy `python maps/all-the-time/rebuild.py` bằng Python 3.10 trở lên để tạo lại chart.

## Chạy thử

Trong launcher, chọn **Backdrop FX** trước khi bấm **Play**. Khi đang phát, nhấn **F** để chuyển lần lượt qua **Off → Aurora → Sakura → Orbit → Off**.

Bạn có thể bấm xuyên qua nền, hiệu ứng và lời bài hát không viền, kể cả ngay trên chữ. Cửa sổ có thanh tiêu đề vẫn nhận chuột bình thường. Nếu đã bấm sang ứng dụng khác, dùng Alt+Tab quay lại Window Dance để dùng phím tắt.

| Kiểu | Hình ảnh |
| --- | --- |
| Aurora | Dải cực quang xanh tím chuyển động cùng sao nhỏ |
| Sakura | Hai lớp cánh hoa hồng rơi và xoay với tốc độ khác nhau |
| Orbit | Vòng sáng đổi màu với một điểm sáng chạy quanh, co giãn theo nhịp |

Các hiệu ứng được vẽ trên GPU, không cần tải ảnh hoặc bật Random Image. Launcher mặc định chọn **Off**. Hãy thử ở đầu Still Shining. Hiệu ứng chỉ hiện qua phần trong suốt của nền toàn màn hình và tự ngắt khi có cửa sổ nhỏ đang dùng chung phòng với nền. Map không có nền toàn màn hình như First Dance sẽ không hiện hiệu ứng này.

Bật **Control open desktop windows** hoặc thêm `--user-windows` để tối đa 7 cửa sổ ngoài di chuyển theo map, kể cả khi đi qua mép màn hình chính. Hãy để Folder ở kích thước thường trước khi chạy. Trình phát bỏ qua cửa sổ thu nhỏ hoặc phóng to hết màn hình. Khi map ẩn cửa sổ hoặc bạn thoát bằng Esc, trình phát yêu cầu ứng dụng trả cửa sổ về vị trí và kích thước ban đầu.

Mở `bin\WindowDance.exe` để chọn map. Bật **Random Image** để các cửa sổ 1–7 mang ảnh JPG, JPEG, PNG hoặc BMP từ Pictures và các thư mục con. Game xáo trộn danh sách, ưu tiên ảnh đủ sáng và nạp dần trong lúc chạy. Kiểu **Fill** giữ tỷ lệ ảnh, cắt phần dư quanh tâm để phủ kín cửa sổ khi đổi kích thước. Ảnh gốc được giữ nguyên. Chế độ này hoạt động độc lập với tùy chọn điều khiển cửa sổ ngoài.

Map không cần tag để chạy chế độ ảnh. Sự kiện `RandomImage` đổi ảnh trên cửa sổ có thanh tiêu đề gần `position` nhất tại nhịp đó. Cửa sổ đang hiện lời và nền toàn màn hình giữ nguyên. Có thể chạy từ PowerShell ở thư mục gốc dự án.

```powershell
.\bin\WindowDance.exe --map first-dance
.\bin\WindowDance.exe --map weird-circle --random-image
.\bin\WindowDance.exe --map still-shining
.\bin\WindowDance.exe --map still-shining --fx=aurora
.\bin\WindowDance.exe --map nimbasa-core --fx=sakura
.\bin\WindowDance.exe --map still-shining --fx=orbit
```

**Esc** thoát, **Space** tạm dừng hoặc tiếp tục, **M** bật tắt tiếng. Still Shining có các đoạn chớp sáng và glitch. First Dance là ví dụ 16 giây có hai cửa sổ, nhạc 120 BPM và 4 phách mỗi ô.

Khi chuyển sang máy khác, mang theo `bin\WindowDance.exe` và `maps\`, giữ cấu trúc thư mục. Cũng có thể đặt `maps\` cạnh EXE. Bản tương thích `bin\StillShining-Rust.exe` dùng cùng engine và cùng thiết lập mặc định.

## Tạo map cho bài khác

Dùng một file Ogg Vorbis và BPM đã đo. Công cụ Python tạo mẫu hai cửa sổ trong thư mục mới. Công cụ không tự nhận diện nhịp hay cấu trúc bài.

```powershell
python .agents/skills/window-dance/scripts/new_map.py bai-moi "D:\Music\bai-moi.ogg" --bpm 120 --meter 4 --offset-ms 0 --title "Bài mới"
```

Sửa `maps/bai-moi/chart.json` theo [hướng dẫn event](.agents/skills/window-dance/references/map.md). Đổi `maps/default.txt` thành `bai-moi` nếu muốn dùng bài này khi mở EXE. Để nhờ AI chỉnh map, dùng [skill window-dance](.agents/skills/window-dance/SKILL.md).

> Dùng $window-dance để dựng chuyển động theo bài này. Cho cửa sổ bass đáp xuống phách mạnh, cửa sổ giai điệu trả lời ở phách nhẹ và thu về giữa khi bài kết thúc. Kiểm tra map trước khi chạy.

## Kiểm tra và build

```powershell
Start-Process .\bin\WindowDance.exe -ArgumentList '--test --map first-dance' -Wait -WindowStyle Hidden
Get-Content .\bin\standalone-test.txt
```

Chế độ này kiểm tra timeline và phần đầu file OGG, không mở cửa sổ hay phát nhạc. Nếu nạp map thất bại, xem `bin/map-error.txt`. Danh sách `unresolved_tags` cho biết những tag được gọi mà thiếu định nghĩa.

Mã Rust nằm trong `engine/src`. Khi sửa engine, chạy `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1` ở thư mục gốc. Script dùng Rust, Cargo và các thư viện đã lưu cục bộ. Máy mới cần chạy `cargo fetch --locked` trước. Kiểm thử hồi quy trong `tests/maps` dùng dữ liệu Still Shining.

Bản Lite hỗ trợ một BPM cố định mỗi bài. Các sprite và một số hiệu ứng hạt chưa được render. Danh sách cụ thể nằm trong hướng dẫn event.
