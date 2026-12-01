# TaskFlow

Ứng dụng desktop quản lý công việc dùng Tauri, Rust, Vue và TypeScript.

Từ thư mục có `package.json`, chạy:

```bash
pnpm install --frozen-lockfile
pnpm tauri dev
```

- `src/App.vue` là giao diện chính.
- `src-tauri/src/lib.rs` là nơi đăng ký các command Rust cho Vue.
- `src-tauri/tauri.conf.json` cấu hình cửa sổ và đóng gói.

Dùng `pnpm tauri build` để đóng gói cho hệ điều hành đang build.
