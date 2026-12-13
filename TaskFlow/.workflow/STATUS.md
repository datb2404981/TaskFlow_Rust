# SE Workflow Status — TaskFlow

- **Dự án:** TaskFlow
- **Giai đoạn:** 2. Xây dựng & Test (`M1 — Bước BE`)
- **Nhịp:** `control`
- **Mức:** `lean`
- **Chế độ AI:** `advise` (chỉ đọc & tư vấn)
- **Nhánh Git:** Chưa khởi tạo (`no git`)
- **Trạng thái duyệt:** Đang thực hiện `M1 (BE)` — chờ bạn code & xác nhận xong BE

## Modules (theo Checklist Thực hành Tauri 2)

| ID | Tên module | Phạm vi | Nhánh | Trạng thái | Kiểm chứng |
| --- | --- | --- | --- | --- | --- |
| M1 | Chặng 1: Khởi tạo dự án, IPC & Chuẩn hóa lỗi | `full` | - | Đang làm (BE) | Chưa chạy |
| M2 | Chặng 2: State trên RAM (`State<T>` & `Mutex`) | `full` | - | Chờ | Chưa chạy |
| M3 | Chặng 3: Lưu trữ bền vững với Rust SQLx & Transaction | `full` | - | Chờ | Chưa chạy |
| M4 | Chặng 4: Events, Channels, Plugins & Capabilities | `full` | - | Chờ | Chưa chạy |
| M5 | Chặng 5: Desktop UX, Vòng đời app & Đa nền tảng | `full` | - | Chờ | Chưa chạy |

- **Giai đoạn 3 (QA tích hợp):** Chạy & nghiệm thu **10 Test Cases Bắt Buộc** (Bypass UI, SQL Injection, NotFound, Persistence, Migration v1->v2, Rollback, Memory Leak, XSS, Capabilities, Release Build) + `cargo fmt`, `cargo clippy`, `cargo test`, `pnpm build`.
- **Giai đoạn 4 (Bàn giao):** Chặng 6 — `pnpm tauri build`, test cài đặt `.dmg` / `.exe` (asset paths & permissions) và (tùy chọn) GitHub Actions `tauri-apps/tauri-action`.

## Checklist Giai đoạn 1 — Chuẩn bị (`control` / `lean`)

- [x] **1.1** Chốt mục tiêu, kiến trúc tổng thể & phân rã module (M1–M5 + Stage 3/4)
- [x] **1.2** Chốt tiêu chí đạt (Acceptance Criteria) và lệnh kiểm chứng cho M1 & toàn bộ 10 Test Cases
- [x] **1.3** Chốt phần UI tối thiểu cho M1 (footer hiển thị tên OS từ `get_app_info()`)
- [x] **1.4** Duyệt hoàn tất chuẩn bị để mở khóa Stage 2 (`M1`)

## Nhánh song song — Sync iroh + yrs (Đạt, phần A) — timebox 11–13/12

**Quyết đã chốt:**

- **Q1:** (A) Todo list chia sẻ nhiều máy làm cốt lõi — `yrs::Map` theo `id` (title, done, priority) + fractional index cho thứ tự; (C) presence broadcast heartbeat qua iroh topic mỗi 2s làm phụ.
- **Q2:** (A) CLI trước (`cargo run`, 2 terminal = 2 "máy"), ngày 3 mới bọc Tauri v2 nếu còn thời gian.
- **Lý do:** ép viết đúng pattern `Map theo id + Fractional Indexing` của `AGENTS.md`; schema gần `Page/Element` của DrawTeam nên bài học chuyển thẳng được; core tách crate → ước tính ~60–70% code dùng lại cho DrawTeam.

**TODO theo lịch:**

- [ ] **G1 (11/12 sáng):** Tạo workspace Cargo `crates/core` + `crates/cli`; định nghĩa schema `Todo { id: Uuid, title, done, priority }` trong `yrs::Doc` (Map theo id). Chưa đụng iroh.
- [ ] **G2 (11/12 chiều):** Viết `apply_command(doc, cmd)` + `merge_update(local, remote)` trong core; `cargo test` tạo 2 doc, apply command khác nhau, merge 2 chiều, assert hội tụ.
- [ ] **G3 (12/12):** Bọc iroh gossip vào core (topic broadcast `DocUpdate`, nhận thì `merge_update`); CLI 2 terminal test sync thật; presence heartbeat 2s; `cargo fmt` + `cargo clippy` + `cargo test`.
- [ ] **G4 (13/12):** Bọc Tauri v2 (command `invoke` gọi core) + UI list tối giản (add/delete/toggle); ghi bài học vào `docs/` cho team. Nếu hụt UI thì dừng đúng timebox, không ảnh hưởng checkpoint 18/12.

**Kiểm chứng nhánh song song:** `cargo test` trong `crates/core` (test hội tụ 2 doc) + chạy `cargo run` ở 2 terminal, thêm task ở terminal 1 thấy ở terminal 2.
