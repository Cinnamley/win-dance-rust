# Still Shining · Ghép mảnh cửa sổ

Đọc 04 và 06 trước. Các mốc tính từ đầu shining.ogg, 180 BPM, 8 phách mỗi ô. Ký hiệu 44/6.25 là ô 44, phách 6,25. Mỗi tệp JSON là trích đoạn dữ liệu tham khảo, không phải map phát độc lập.

| Tệp | Đoạn nhạc | Điều cần học |
|---|---|---|
| [01](shards/01-cross-halves.json) | 0:47.33–0:54.67 | Khung 1 và 4 nhìn hai vùng X 25 và 75 ở zoom 200 rồi đổi bên. |
| [02](shards/02-stagger-orbit.json) | 1:29.67–1:36.00 | Tách lệch ¾ phách, đổi kích thước, chuyển sang Ellipse rồi thu cụm. |
| [03](shards/03-slice-fan.json) | 1:41.33–1:45.67 | Thay đổi vùng nhìn của khung 1 khi lần lượt đưa các khung 4–7 vào. |
| [04](shards/04-break-rejoin.json) | 1:53–1:57 | Hai nửa văng ngang, trở lại theo chiều dọc, ép mép, nhập và nảy. |
| [05](shards/05-corner-rebound.json) | 1:57.67–2:00 | Bốn góc lao vào lệch nhịp rồi đổi chiều trước khi tới đích. |
| [06](shards/06-third-panels.json) | 2:00.83–2:02.67 | Ba dải hẹp, chuyển quyền hiển thị sang khung 1, mở rộng dần. |
| [07](shards/07-swap-crops.json) | 3:28.67–3:45 | Cặp 4 và 5 đổi vùng X 30/70 ở zoom 200. |
| [08](shards/08-break-variation.json) | 3:50.33–3:54.33 | Đối chiếu với 04, chú ý nội dung của các khung phụ ở 87/7. |
| [09](shards/09-third-variation.json) | 3:58.17–4:00 | So thứ tự ghép ba dải với 06 ở lần nhạc quay lại. |

## 04 · Từ hai nửa về một khung

1. **43/6–6.875.** Khung 1 thu rộng 0,75 rồi 0,5, neo cạnh phải. Từ 6,5 đến 6,875, thay position và zoom của hai viewport cách nhau ⅛ phách. Đây là phần giật nội dung trước cú tách.
2. **43/7.** Cùng trỏ vào Room 0. Hai viewport nhìn [25,50] và [75,50] ở zoom 100. Cả hai khung có scale [0.5,1]. Tâm ngoài desktop tiến tới X 45/55. Hai hệ tọa độ khác nhau.
3. **43/8 → 44/4.** Phóng hai khung tới X −50/150. Ở 44/3 chuyển sang [25,150] và [75,−50] khi khuất. Tới 44/4 kéo chúng về Y 25/75. Khung 4 chạy một câu riêng trong khoảng trống.
4. **44/6 → 6.25.** Y cùng về 50 trong một phách. X bung ra 15/85 trong ¼ phách rồi về 50 trong ¾ phách. Giữ null ở trục đang chạy. Không gộp hai Move trùng thời điểm thành một lệnh.
5. **44/6.5.** Trong lúc tâm còn di chuyển, đổi cả hai sang [1,0.5] trong nửa phách, Fill, InCubic. Khung 1 neo LeftEdge, khung 2 neo RightEdge.
6. **44/7 → 7.75.** Ẩn khung 2, trả khung 1 về [1,1], chuyển nội dung về OnTop ở [50,50]. Cùng phách ép [0.8,1.2] trong ¼ phách rồi nhả [1,1] trong ½ phách, OutExpo. Giữ nguyên thứ tự resize tức thời và resize có thời lượng.

## 06 · Ba dải thành một hình

- **46/4–5.25.** Khung 1 rộng 0,3334, khung 0 và 4 rộng 0,3333. Khung 0 neo phải nhìn X 83, khung 4 neo trái nhìn X 17. Kiểm tra trạng thái kế thừa của khung giữa.
- **46/6–6.5.** Hai khung ngoài tiến đến X 30 và 70. Khung 0 bắt đầu thu về tâm trước.
- **46/7.** Đưa khung 0 ra dưới. Trong một phách, khung 1 mở tới [0.6667,1] neo phải, đồng thời kéo vùng nhìn tới [66.67,50] bằng OutQuint. Khung 4 vẫn giữ phần còn lại.
- **46/7.875–8.** Ẩn khung 4 rồi mở khung 1 tới [1,1] và trả vùng nhìn về [50,50] trong một phách. Đoạn trích kéo đến biên ô 47 để bao gồm thời gian chuyển.

## Áp dụng vào bài mới

Dùng một room có nội dung thật để các mảnh nhìn vào cùng hình. Nếu room trống thì chỉ thấy viền. SetWindowContent.position chọn vùng trong hình, NewWindowDance.position điều khiển tâm khung ngoài desktop, WindowResize điều khiển hình dạng và cạnh neo. Đừng dùng cùng một cặp tọa độ cho cả ba. Kiểm tra zoom, camera, viền và bề rộng tối thiểu trước khi kết luận đường nối khít.

Nếu giữ nền riêng ở khung 0, ánh xạ vai trò khung 0 trong cụm 06 sang một khung nhảy trống, ví dụ 6. Đổi y, thứ tự trước sau và các lệnh trong tag liên quan. Không thay roomIndex 0 thành 6. Giữ room 3 riêng cho FX ở map mới. Chọn điểm nhập theo tiếng nhấn thật, lùi từng lệnh theo db tương đối và chuyển lại theo tempo bài đích. Thử riêng lớp mảnh trước khi thêm flash. Studio chỉ mô phỏng hình chữ nhật và lời, cần xem player để xác nhận đường nối nội dung.

## Đọc dữ liệu

Mở [index.json](shards/index.json). Trong từng tệp, cues là danh sách thực thi đã bung tag, chỉ giữ chuyển động, nội dung cửa sổ, xếp lớp, camera và FX được liệt kê trong script. db tính bằng phách từ đầu đoạn, sec là giây tuyệt đối. event giữ tham số nguồn. sourceIndex là chỉ số từ 0 trong events gốc, via là chuỗi chỉ số TagAction. trackIndices trỏ vào cues, global chứa lệnh chung. calls để truy nguyên, không chạy lại cùng cues. lastCommandsOnly chỉ là lệnh gần nhất mỗi loại, không phải trạng thái tween hoàn chỉnh. Phát map gốc từ đầu để phục hồi trạng thái.

Dùng scripts/extract_shards.py để trích lại từ assets/still-shining trong skill. Khi chuyển cảnh phức tạp, viết event trực tiếp trong chart hoặc script dựng bài. Mẫu phrase.py chỉ hỗ trợ một phần lệnh và không tái tạo camera hay neo mép.
