# 🌀 Bình Định Storm Tracker — Theo dõi bão & trú ẩn

> Ứng dụng Rust/WebAssembly **mô phỏng** bão số 9 & số 10/2026 và điểm trú ẩn tại Bình Định.
> **Cập nhật 09/11/2026** — cao điểm mùa mưa lũ 2026 miền Trung (tháng 10–12/2026).
> Tác giả: **HTK – 0396241674**.

## ⚠ Kịch bản mô phỏng tại Bình Định, mùa mưa lũ 2026

Tháng 11/2026, bão số 9 và bão số 10 liên tiếp đổ bộ dải bờ biển **Quy Nhơn – Phù Cát – Hoài Nhơn**,
gây gió giật cấp 12–13, sóng 5–7m, mất điện diện rộng 3–7 ngày. Lũ sông Kôn dâng cao đe dọa
Tuy Phước, An Nhơn; sạt lở tại An Lão, Vĩnh Thạnh, Tây Sơn; ngập úng đô thị Quy Nhơn;
xói lở bờ biển Nhơn Lý, Cát Tiến, Mỹ Thành; tàu cá gặp nạn khi biển động cấp 7–8.
Người dân cần một kênh tra cứu nhanh: đường đi bão, timeline 72h, điểm trú ẩn, checklist phòng bão.

## ✨ Tính năng

- **Rust SPA** với History API: Trang chủ, Theo dõi bão, Giới thiệu, 404.
- **Bản đồ SVG đường đi bão**: bão số 9 (→ Quy Nhơn) và bão số 10 (→ Phù Cát – Hoài Nhơn), phân biệt vị trí quá khứ / hiện tại (pulse) / dự báo, click xem chi tiết từng điểm.
- **Timeline 72 giờ** (09/11 – 12/11/2026), 13 mốc mỗi 6 giờ, màu theo mức cảnh báo đỏ/cam/vàng/xanh.
- **20 điểm trú ẩn** kiên cố, lọc theo huyện (Quy Nhơn, Phù Cát, Hoài Nhơn, Tuy Phước, An Nhơn, An Lão, Vĩnh Thạnh), sức chứa + trạng thái + điện thoại.
- **Checklist chuẩn bị bão** 3 giai đoạn, tiến độ lưu `localStorage`.
- Responsive 375px – 1440px, UI tiếng Việt.
- Toàn bộ mock data gắn nhãn **"Dữ liệu mô phỏng – cập nhật 09/11/2026"**.

## Chạy và kiểm thử

Dùng Rust stable trong thư mục gốc. Bản WebAssembly và bộ nạp đã có sẵn trong `public/`. Máy chủ xem trước dùng cùng thư mục tĩnh và cùng quy tắc điều hướng như Vercel.

```sh
cargo test --locked
cargo run --locked
```

Mở http://127.0.0.1:3000 hoặc đặt biến `PORT` để đổi cổng. Vào `/tracker`, chọn lần lượt hai cơn bão, nhấn một điểm bằng chuột, Enter hoặc phím cách, đổi huyện và đánh dấu một mục. Tải lại trang để kiểm tra tiến độ. Dữ liệu cũ dùng khóa `htk-storm-checklist-2026` vẫn đọc được. Khi trình duyệt chặn lưu trữ, ứng dụng hiển thị cảnh báo và giữ tiến độ cho đến khi tải lại trang.

## Biên dịch giao diện

`src/lib.rs` đọc dữ liệu mẫu trong `src/data/mock.json`, `src/views.rs` tạo nội dung HTML và SVG, `src/browser.rs` xử lý sự kiện và điều hướng. Có thể sửa các trang tĩnh trong `src/views/`. Sau khi thay đổi mã nguồn hoặc dữ liệu, chạy lại lệnh PowerShell bên dưới và lưu cả hai tệp được tạo là `public/app.js` và `public/app_bg.wasm`.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.132 --locked
./build.ps1
cargo test --locked
```

## Chạy bản React để đối chiếu

Mã nguồn React 18, React Router 6 và Vite 5 vẫn nằm ở `index.html`, `src/main.jsx`, `src/App.jsx`, `src/components/` và `src/pages/`. Hai bản cùng dùng dữ liệu trong `src/data/mock.json`. Vite đặt `publicDir: false` để tách bản React trong `dist/` khỏi bản Rust trong `public/`.

```sh
npm ci
npm run dev      # http://localhost:5173
npm run build    # dist/
npm run preview
```

Đối chiếu hai bản ở chiều rộng 375 và 1440 px. Kiểm tra cả 18 điểm trên bản đồ, 13 mốc thời gian, 8 lựa chọn khu vực, 20 điểm trú ẩn và 13 mục chuẩn bị. Thử các nút quay lại và tiến tới của trình duyệt, sau đó mở một đường dẫn lạ để kiểm tra trang 404.

## Triển khai

Cấu hình `vercel.json` phục vụ `public/` và chuyển các đường dẫn ứng dụng về `index.html`. Địa chỉ đã cấu hình là https://binhdinh-storm-tracker.vercel.app (xem `deploy_url.txt`).

## 📞 Liên hệ HTK – 0396241674 – 09/11/2026

- 👤 Tác giả: **HTK**
- 📞 Hotline/Zalo: **0396241674** — [https://zalo.me/0396241674](https://zalo.me/0396241674)
- ✉ Email: **htk.contact@gmail.com**
- 🗓 Cập nhật: **09/11/2026**

---

© 2026 HTK · Hotline/Zalo: 0396241674 · Email: htk.contact@gmail.com

*Lưu ý: dữ liệu trong ứng dụng là mô phỏng phục vụ cộng đồng, không thay thế bản tin chính thức của Đài KTTV.*
