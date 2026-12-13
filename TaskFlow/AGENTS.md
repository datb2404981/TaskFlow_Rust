# TaskFlow - Architecture & Conventions

- **Tech Stack**: Tauri 2 + Rust (edition 2024, `serde`, `serde_json`) + Vue 3.5 + TypeScript 6 + Vite 8.
- **Package Manager & Commands**: `pnpm` (`pnpm dev`, `pnpm build`, `pnpm tauri dev`, `pnpm tauri build`); Rust checks in `src-tauri/`: `cargo fmt`, `cargo clippy`, `cargo test`.
- **Workspace Layout**:
  - `src/`: Vue 3 frontend (strict TypeScript, no `any`).
  - `src-tauri/src/`: Rust backend & Tauri IPC commands (register handlers in `lib.rs`).
- **Rules**: Keep changes minimal; read files > 120 lines via `read_focus`.

## Quy tắc viết code (Chống lỗi lặp)
1. **Không tự chế thuật toán phức tạp**: Không tự viết parser ngày tháng, UUID/crypto tự chế hay thuật toán phi chuẩn khi chưa cần; ưu tiên kiểu/API đơn giản hoặc thư viện có sẵn trong manifest. Nếu thêm crate mới, nêu rõ lý do và cập nhật manifest.
2. **Đúng kiểu tham chiếu & ownership**: Dùng `&Path` / `&str` / `&[u8]` thay vì truyền nhầm kiểu unsized (`Path`, `str`, `[u8]`) theo giá trị; không `drop()` sớm biến khi còn dùng lại hoặc khi đã hết scope tự nhiên.
3. **Đồng bộ mọi nơi đổi type/enum/hàm**: Khi đổi tên struct, field, variant hoặc chữ ký hàm, liệt kê và cập nhật đủ định nghĩa, pattern `match`, caller và `#[cfg(test)]` trong cùng lượt.
4. **Không nuốt tham số & không bỏ sót trạng thái**: Mọi tham số nhận vào hàm phải được dùng hết (không bỏ rơi `description`, `updated_at`, hay báo `NotFound` khi ID không tồn tại).
5. **Tự kiểm tra trước khi xuất**: Trước khi trả code, kiểm tra lại (a) kiểu tham số & return type, (b) mọi field/variant/import đều khớp tên thật trong file, (c) không có hàm/biến bị dùng sai vòng đời, và chạy `cargo test` / `cargo clippy` xác nhận.

<!-- AUTO_MAP_START -->
## Files & Key Symbols
- `vite.config.ts` (32 lines): host:5
- `src/App.vue` (2236 lines): WEIGHT_OPTIONS:15, tasks:21, folders:22, activeFolderId:23, folderMembers:24, profile:25, osLabel:26, isLoading:27, isSubmitting:28, errorMessage:29, quickTitle:31, isModalOpen:32
- `src/main.ts` (5 lines): no top-level symbols
- `src/vite-env.d.ts` (7 lines): component:5
- `src/types/task.ts` (45 lines): TaskWeight:1, DeviceProfile:3, TeamMember:8, TeamFolder:14, Task:21, CommandErrorType:35, CommandError:37, AppInfo:42
- `src-tauri/build.rs` (3 lines): main:1
- `src-tauri/src/commands.rs` (201 lines): os_name:12, os_name:17, os_name:22, AppInfo:28, get_app_info:33, get_profile:40, update_profile_name:45, list_folders:53, create_folder:58, list_folder_members:66, add_folder_member:74, list_tasks:86
- `src-tauri/src/error.rs` (15 lines): CommandError:6
- `src-tauri/src/lib.rs` (61 lines): run:19
- `src-tauri/src/main.rs` (6 lines): main:4
- `src-tauri/src/models.rs` (118 lines): TaskWeight:5, from:10, from:20, default:26, DeviceProfile:33, TeamMember:40, TeamFolder:48, Task:57, default_folder_id:76, normalize_due_date:81, new:93
- `src-tauri/src/p2p.rs` (266 lines): SYNC_ALPN:17, TICKET_PREFIX:18, MAX_SYNC_MSG_BYTES:19, FolderTicket:22, SyncRequest:29, SyncResponse:37, SyncHandler:44, fmt:50, accept:56, P2pService:95, start:103, create_invite_ticket:139
- `src-tauri/src/services.rs` (500 lines): PERSONAL_FOLDER_ID:15, ServiceState:18, TaskService:25, new:31, get_profile:55, update_profile_name:60, list_folders:93, create_folder:98, list_folder_members:125, add_folder_member:132, list:152, add:160
- `src-tauri/src/storage.rs` (88 lines): save_doc:15, load_doc:28, init_db:43, ensure_column:64, connect_and_init:75
- `src-tauri/src/sync.rs` (229 lines): TASKS_MAP_NAME:7, MEMBERS_MAP_NAME:8, Command:12, tasks_map:42, members_map:46, read_tasks:50, update_task:58, apply_command:76, encode_update:122, merge_update:127, list_tasks:136, list_members:148
- `src-tauri/src/entity/mod.rs` (1 lines): no top-level symbols
- `src-tauri/src/entity/task.rs` (22 lines): Model:7, Relation:20
<!-- AUTO_MAP_END -->
