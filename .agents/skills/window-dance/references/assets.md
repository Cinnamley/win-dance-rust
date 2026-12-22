# Từ ảnh đến chuyển động

Chạy lệnh từ gốc repo. Nếu đã tách thư mục skill ra riêng, đổi biến `$wd` thành đường dẫn thư mục đó. Dùng Python 3.9 trở lên. Các script dùng thư viện chuẩn.

## Học từ map chạy được

```powershell
$wd = ".agents/skills/window-dance"
python -B "$wd/scripts/study.py" --bars 2 3 --art
python -B "$wd/scripts/study.py" --bars 34 36
python -B "$wd/scripts/study.py" --bars 71 71 --art
```

Đọc từng dòng theo giây, ô/phách, chỉ số trong `events` tính từ 0, tên lệnh và tham số. `2132->2057` nghĩa là lệnh 2132 gọi lệnh con 2057. Bộ lọc `--art` liệt kê ảnh và chỉ in Move, SetVisible. Bỏ cờ để xem đồng thời cửa sổ, lời và VFX. Lệnh khi bắt đầu đoạn có thể kế thừa tween, camera và trạng thái từ những ô trước.

| Mốc trong Still Shining | Đọc gì trong chart | Khi dựng bài mới |
|---|---|---|
| 2/8 → 3/1, 5,000 → 5,333 giây | 106 và 111 đặt scale khi còn ẩn. 126 và 131 bật Ribbon và Grid ở phòng 1. | Đặt tư thế trước điểm rơi, bật đúng kick. Dùng phòng của nền thật. Hai script tạo map ở đây dành phòng 3 cho nền. |
| 11/1, 26,667 giây | Tắt Grid, xoay Ribbon 90° và đặt scale Y bằng 25. | Đổi hướng khi đổi câu, chừa khoảng trống cho lời. |
| 22/7, 58 giây | Hai Wipe trượt từ X −75 tới 175 trong 4 phách, lệch nhau ¼ phách. Cùng PNG, hai ID, hai màu. | Chọn thời gian theo đoạn chuyển của bài mới, kiểm tra lúc cạnh ảnh đi qua tâm. |
| 71/2, 187 giây | Tag baseball đặt bóng ngoài mép. Sau ½ phách bóng hiện và xoay. | Dùng mốc tương đối giữa các lệnh. Xem cả 2 lần gọi để tránh cộng lại số ô của nhóm. |

Trong bản mẫu có ba lệnh trỏ tới hai ID thiếu và bốn đối tượng nhân vật thiếu PNG. `unbound` đánh dấu lệnh không có class vẽ. Bỏ các tham chiếu này khi dựng mới. Chỉ dùng `relativeTags` cho nhóm cần lấy lệnh sớm nhất làm mốc 0. Với tag thường, viết mốc cục bộ từ 1/1 để giữ cả khoảng chờ.

## Chọn cách làm

- Dùng `--source reference` nếu nét mẫu hợp bài. Script sao chép đúng một PNG, không phụ thuộc đường dẫn map mẫu lúc phát.
- Dùng `--source generate` cho Grid chấm 16×16, Ribbon sóng 64×16 hoặc Spark tia 17×17. Đổi hàm alpha trong bản sao script khi cần hình khác. Giữ đường nối chu kỳ liền mạch.
- Dùng `--source "art/my-cloud.png"` với ảnh tự vẽ hoặc ảnh người dùng cung cấp. Ưu tiên RGBA nền trong suốt, mỗi chiều từ 1 đến 2048 px. Giữ màu gốc của ảnh nhiều màu bằng `--color original`. Dùng nét trắng cho mặt nạ đổi màu.

### Ví dụ chạy với nhạc mới

Thay song.ogg và số đo trước khi chạy. Ví dụ minh họa 120 BPM, 4 phách mỗi ô. Lệnh đầu tạo cả thư mục, sao chép bản thu và thêm lưới chấm ở hai ô đầu.

```powershell
$wd = ".agents/skills/window-dance"
python -B "$wd/scripts/new_map.py" night-drive song.ogg --bpm 120 --meter 4 --art generate
python -B "$wd/scripts/study.py" --map maps/night-drive --bars 1 3 --art
```

### Ví dụ ghép nhiều lớp trên bản nháp

Bài tập dưới đây chỉ minh họa mốc 16 giây trong cues.json. Cho map thật, thay thời gian, title, song và các track bằng dữ liệu đã đo, rồi đặt OGG đúng tên cạnh chart. Tạo thư mục trống trước. Mỗi bước ghi tệp mới để không ghi đè bản đã làm.

```powershell
$wd = ".agents/skills/window-dance"
$m = "maps/relay-study"
New-Item -ItemType Directory -Path $m
python -B "$wd/scripts/phrase.py" "$wd/references/cues.json" "$m/draft.json"
python -B "$wd/scripts/deco.py" "$m/draft.json" "$m/layer.json" Ribbon wave --source reference --start 0 --length 8 --color 99D9EA
python -B "$wd/scripts/deco.py" "$m/layer.json" "$m/chart.json" Spark hit --source generate --start 8 --length 1 --room 1 --color FFE7AA
python -B "$wd/scripts/study.py" --map $m --bars 1 4 --art
```

`--start` đếm từ 0 theo phách sau offset. `--length` tính theo phách. Với meter 4, start 8 là ô 3 phách 1. Ở 120 BPM với offset 125 ms, Spark xuất hiện tại 4,125 giây và biến mất tại 4,625 giây. Phòng 1 dùng chung cho các khung nhảy của phrase.py nên một Spark có thể xuất hiện ở nhiều khung. Nếu chỉ muốn một khung có ảnh, gán riêng một room cho nó và đổi `--room`. Kiểm tra điểm kết thúc trước khi hết nhạc.

## Chọn class theo chức năng

| Class | Ảnh tham chiếu | Cách vẽ |
|---|---|---|
| Grid, Ribbon | squaretile, spiralthing | Lặp ô và dải. Grid phủ 352×198 theo scale, Ribbon cần đủ chiều cao khi xoay. |
| Border, Wipe | whatarethesecalled, transition1 | Viền theo mép và chuyển cảnh. Đổi depth giữa −30 và −31 cho hai lớp Wipe. |
| CloudNear, CloudFar | clouds1, clouds2 | Mây phản chiếu mép, trôi hai tốc độ. Dùng ảnh 352×198. |
| Ball, Spark | baseball, fireworkpre-explosion | Vật thể nhỏ có vị trí, xoay, thu nhỏ. Chọn đường đi theo nhạc. |
| Halo, Grain, Haze | brokenglow, granularcircl1, granularcirclblur2 | Quầng sáng và hạt tròn. Grain và Haze lấy alpha khi tô màu. Kiểm tra phần bị cắt khi phóng to. |

Chỉ chép `chart.json`, OGG, thư mục `deco/` và các phụ thuộc thật vào map giao. Tên trong `filename` chỉ là tên PNG. Mỗi đối tượng có id riêng, `assetClass` đúng chữ hoa, `rooms`, `visible` và `depth`. Bật `decoLayer:true`. `Move.target` và `SetVisible.target` phải trùng ID. Ví dụ tối thiểu ghép vào chart đã có nhạc và phòng 3 cho nền.

```json
{
  "decoLayer": true,
  "colorPalette": ["99D9EAFF"],
  "decoColors": {"Ribbon":"pal0"},
  "decorations": [{"id":"wave","type":"Sprite","assetClass":"Ribbon","filename":"wave.png","rooms":[3],"depth":1,"visible":false}],
  "events": [
    {"bar":1,"beat":1,"type":"Move","target":"wave","position":[50,50],"scale":[1,22],"duration":0},
    {"bar":1,"beat":1,"type":"SetVisible","target":"wave","visible":true},
    {"bar":3,"beat":1,"type":"SetVisible","target":"wave","visible":false}
  ]
}
```

Ưu tiên `color` riêng rồi đến `decoColors[assetClass]`, cuối cùng là ảnh gốc. `pal0` là phần tử đầu tiên. Có thể dùng RRGGBB hoặc RRGGBBAA. Script gán `color` trực tiếp, hãy bỏ trường này nếu muốn kế thừa màu class. Không thay cả bảng màu đã có. VFX có màu riêng trong event hoặc shader. Đừng dùng RandomImage để nạp PNG trang trí.

## Trước khi giao

- Chạy player với `--test --map <slug>` và kiểm tra số PNG độc nhất, số sprite, tag lỗi, thời điểm đầu/cuối. Phát lại để xem cạnh màn hình, alpha, màu và chuyển lớp. D bật tắt deco. `--no-deco` bỏ nạp ảnh. Studio chưa mô phỏng phần PNG.
- Giữ tiêu đề và lời Jizura tắt ở Still Shining. Bài mới mặc định không thêm chữ lặp. Chỉ dựng lời khi có yêu cầu hoặc mốc lời phù hợp. Không sao chép kỹ thuật, nhạc hoặc toàn bộ timeline của bài mẫu vào bài mới.
