# SE Workflow Status — TaskFlow

- **Dự án:** TaskFlow
- **Giai đoạn:** 1. Chuẩn bị (`1.3 Thiết kế UI tối thiểu M1`)
- **Nhịp:** `control`
- **Mức:** `lean`
- **Chế độ AI:** `advise` (chỉ đọc & tư vấn)
- **Nhánh Git:** Chưa khởi tạo (`no git`)
- **Trạng thái duyệt:** Chờ duyệt bước `1.3`

## Modules (theo Checklist Thực hành Tauri 2)

| ID | Tên module | Phạm vi | Nhánh | Trạng thái | Kiểm chứng |
| --- | --- | --- | --- | --- | --- |
| M1 | Chặng 1: Khởi tạo dự án, IPC & Chuẩn hóa lỗi | `full` | - | Chờ Stage 1 | Chưa chạy |
| M2 | Chặng 2: State trên RAM (`State<T>` & `Mutex`) | `full` | - | Chờ | Chưa chạy |
| M3 | Chặng 3: Lưu trữ bền vững với Rust SQLx & Transaction | `full` | - | Chờ | Chưa chạy |
| M4 | Chặng 4: Events, Channels, Plugins & Capabilities | `full` | - | Chờ | Chưa chạy |
| M5 | Chặng 5: Desktop UX, Vòng đời app & Đa nền tảng | `full` | - | Chờ | Chưa chạy |

- **Giai đoạn 3 (QA tích hợp):** Chạy & nghiệm thu **10 Test Cases Bắt Buộc** (Bypass UI, SQL Injection, NotFound, Persistence, Migration v1->v2, Rollback, Memory Leak, XSS, Capabilities, Release Build) + `cargo fmt`, `cargo clippy`, `cargo test`, `pnpm build`.
- **Giai đoạn 4 (Bàn giao):** Chặng 6 — `pnpm tauri build`, test cài đặt `.dmg` / `.exe` (asset paths & permissions) và (tùy chọn) GitHub Actions `tauri-apps/tauri-action`.

## Checklist Giai đoạn 1 — Chuẩn bị (`control` / `lean`)

- [x] **1.1** Chốt mục tiêu, kiến trúc tổng thể & phân rã module (M1–M5 + Stage 3/4)
- [x] **1.2** Chốt tiêu chí đạt (Acceptance Criteria) và lệnh kiểm chứng cho M1 & toàn bộ 10 Test Cases
- [ ] **1.3** Chốt phần UI tối thiểu cho M1 (footer hiển thị tên OS từ `get_app_info()`)
- [ ] **1.4** Duyệt hoàn tất chuẩn bị để mở khóa Stage 2 (`M1`)
