# 🐠 Hướng Dẫn Sử Dụng FishTask (v0.1.0)

**FishTask** là phần mềm quản lý thời gian và công việc theo phong cách bể cá — chạy **100% offline trên máy tính Windows**, hoàn toàn miễn phí, không cần tài khoản và không dùng AI.

Mỗi **con cá** trong bể đại diện cho **một công việc**. Hoàn thành công việc để thu thập hình con cá làm huy hiệu!

---

## 1. Cài đặt và mở phần mềm

### Cách 1: Cài đặt (khuyên dùng)
1. Chạy file **`FishTask_0.1.0_x64-setup.exe`** (khoảng 3 MB).
2. Nếu Windows hiện bảng xanh *"Windows protected your PC"* (do phần mềm tự tạo chưa mua chữ ký số):
   - Bấm **More info** → bấm **Run anyway**.
3. Bấm **Next / Install** để cài đặt.
4. Sau khi cài xong, mở **FishTask** từ biểu tượng ngoài **Desktop** hoặc trong **Start Menu**.

### Cách 2: Chạy thẳng không cần cài
- Chỉ cần nháy đúp file **`fishtask.exe`** là dùng được ngay.

---

## 2. Giao diện Bể Cá Chính

### Thanh trên cùng
- **`◀` / `▶` và `Today`**: chuyển giữa các ngày, tuần hoặc tháng; bấm `Today` để quay về hôm nay.
- **`DAY` / `WEEK` / `MONTH`**:
  - **DAY**: hiện toàn bộ cá có lịch trong ngày đó (cá xong rồi sẽ mờ đi).
  - **WEEK / MONTH**: hiện các cá **chưa hoàn thành** trong tuần hoặc tháng đó.
- **`🌊 REEF / CORAL / DEEP / NIGHT / SUNSET / CLEAR`**: đổi nền đại dương:
  - **REEF**: rạn san hô sống động (máy sủi bọt khí, đàn cá nhỏ ở xa, ánh sáng lấp lánh trên cát).
  - **CORAL / DEEP / NIGHT / SUNSET**: 4 phong cách biển khác nhau.
  - **CLEAR**: nền **trong suốt hoàn toàn** — chỉ hiện cá bơi và bong bóng nổi xuyên xuống desktop!
- **`👁 Hide` / `👁 Show UI`**: ẩn toàn bộ thanh nút để ngắm bể cá rộng thoáng.

### Thanh dưới cùng
| Nút | Chức năng |
|---|---|
| **`+ Add Fish`** | Tạo công việc (con cá) mới |
| **`🧭 Modes`** | Sắp xếp công việc theo các chế độ quản lý & tạo tiêu chí riêng |
| **`🍅 Pomodoro`** | Chế độ tập trung đếm ngược 25 phút làm / 5 phút nghỉ |
| **`📜 History`** | Xem lại lịch sử công việc theo từng ngày (Hôm nay & quá khứ) |
| **`🗺 Map`** | Sơ đồ tư duy kết nối giữa các con cá |
| **`🗗 Mini Tank`** | Thu nhỏ thành bể cá mini luôn nổi ở góc màn hình |
| **`🎨 Draw Fish`** | Tự vẽ cá, nhập ảnh PNG và quản lý thư viện cá |
| **`🏅 Badges`** | Bộ sưu tập huy hiệu cá đã hoàn thành |

---

## 3. Tạo và quản lý công việc (Cá)

### Tạo cá mới (`+ Add Fish`)
1. Nhập **Task Title** (tên đầy đủ) và **Short Label** (tên ngắn hiển thị dưới bụng cá, ví dụ `Math`).
2. Chọn **Start / End Date & Time** (có thể kéo dài nhiều ngày).
3. Chọn **Repeat Schedule** nếu muốn cá tự xuất hiện theo lịch:
   - *One-time* (1 lần), *Daily* (hằng ngày), *Specific weekdays* (chọn các thứ Mon–Sun), *Weekly* (hằng tuần), *Monthly* (hằng tháng).
4. Chọn **Cá mẫu** (3 dáng × 8 màu sáng) hoặc chọn **Cá tự vẽ** từ thư viện.
5. Bấm **Create Fish**.

### Xem & sửa chi tiết công việc
Bấm trực tiếp vào **bất kỳ con cá nào đang bơi** để mở bảng chi tiết 2 cột:
- **Sửa thông tin, ghi chú, đổi cá** → bấm **💾 Save**.
- **⏰ Time Slots (Khung xuất hiện):**
  - Một con cá có thể có **nhiều khung giờ khác nhau** (miễn là **không đè lên nhau**).
  - Bấm **✓** để đánh dấu hoàn thành (cá mờ đi trong bể và tự ghi vào **Huy hiệu**).
  - Nếu hết giờ mà chưa làm xong, khung đó tự chuyển nhãn **MISSED** và lưu vào **History**.
- **📁 Shortcuts (Lối tắt file / thư mục):**
  - Bấm **+ File** hoặc **+ Folder** để gắn tài liệu, bài tập, thư mục học tập trên máy.
  - Bấm vào tên lối tắt là mở ngay bằng Windows!
- **🔗 Linked Fish (Tham chiếu cá khác):**
  - Nối con cá này với một con cá liên quan (ví dụ *"Làm xong Toán → làm Lý"*).
  - Bấm vào tên cá liên kết để nhảy thẳng sang trang chi tiết của con cá đó.
- **Criteria (Tiêu chí):** chỉnh *Importance*, *Urgency*, *Duration* hoặc các tiêu chí tự đặt của bạn.

---

## 4. Bể Cá Mini (`🗗 Mini Tank`) & Nhắc việc

Bấm **`🗗 Mini Tank`** để thu gọn app thành một bể cá nhỏ **luôn nằm trên cùng** màn hình (rất nhẹ máy, giới hạn 30 FPS và tự dừng bể lớn phía sau):
- Rê chuột vào mép trên bể mini để **kéo thả đi bất cứ đâu** (lần sau mở lại tự nhớ vị trí cũ).
- Các nút nhỏ trên mép trên:
  - **`🍅`**: bật/tắt đồng hồ **Pomodoro** ngay trong bể mini (đồng bộ 2 chiều với màn hình Pomodoro lớn!).
  - **`🎨`**: đổi nền tĩnh đơn giản (Xanh trời / Bạc hà / Xám tối / **Trong suốt hoàn toàn**).
  - **`🖼`**: chọn **ảnh tĩnh PNG/JPG** bất kỳ trên máy làm nền bể mini.
  - **`🔔`**: bấm thử thông báo nhắc việc.
  - **`⤢`**: phóng to trở lại bể cá chính.
- **Nhắc việc tự động:** cứ mỗi 15 giây app kiểm tra lịch — tới giờ của con cá nào, Windows sẽ gửi **Thông báo góc màn hình (Toast)** và con cá đó sẽ hiện **bong bóng thoại** kèm tiếng "bloop" nhỏ trong bể mini!

---

## 5. Các chế độ quản lý (`🧭 Modes`) & Pomodoro (`🍅`)

- **⏳ Deadline First:** xếp các việc sắp hết giờ lên đầu.
- **▦ Eisenhower Matrix:** chia 4 ô theo *Quan trọng × Gấp*.
- **⚡ Quick Wins:** xếp các việc ngắn nhất lên đầu để làm nhanh lấy đà.
- **⚖ Weighted Score:** kéo thanh trọng số `0–10` cho mọi tiêu chí để app tự tính điểm xếp hạng.
- **⚙ Custom Criteria:** tự tạo thêm tiêu chí riêng (ví dụ: *Độ khó 1–5*, *Năng lượng*, *Cần máy tính Có/Không*).
- **🍅 Pomodoro:** chọn con cá muốn tập trung, tùy chỉnh số phút làm/nghỉ, bấm **▶ Start**. Có thể bấm **🗗 Mini Tank** ngay trong lúc đếm để thu nhỏ ra góc màn hình tiếp tục làm bài!

---

## 6. Tự vẽ cá (`🎨 Draw Fish`), Sơ đồ (`🗺 Map`) & Huy hiệu (`🏅 Badges`)

- **🎨 Fish Studio:**
  - Dùng **✏️ Brush**, **🧽 Eraser**, **🪣 Fill** (đổ màu), **↶ Undo**, **3 Khuôn mẫu có sẵn**, và **4 Con dấu (Stamps)** mắt/sao/tim.
  - Lưu ý vẽ theo hướng dẫn mờ trên khung: **Đuôi bên trái (`← TAIL`), Đầu bên phải (`HEAD →`)** để cá bơi và quay đầu đẹp nhất!
  - Có thể bấm **📥 Import PNG** để đưa tranh vẽ sẵn từ máy vào bể.
- **🗺 Fish Mind Map:** kéo thả sắp xếp tất cả các con cá thành sơ đồ tư duy, nối dây quan hệ giữa các cá, nháy đúp vào cá để mở chi tiết.
- **🏅 Fish Badges:** mỗi lần hoàn thành một khung giờ, hình con cá đó trở thành huy hiệu kèm bộ đếm số lần (`×1`, `×2`, `×12`…).

---

## 7. Sao lưu dữ liệu

Toàn bộ công việc, lịch lặp, cá tự vẽ, liên kết và cài đặt đều lưu gọn trong **1 file duy nhất**:
```text
%APPDATA%\com.fishtask.app\fishtask.db
```
Muốn sao lưu hoặc chuyển dữ liệu sang máy khác, chỉ cần copy đúng file `fishtask.db` này! 🐟
