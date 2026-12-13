# Plan: Giao diện TaskFlow mới

## Scope & Files
- `index.html`: đã có font/icon link → không cần sửa.
- `src/types/task.ts`: tạo mới (Task, CommandError, AppInfo).
- `src/App.vue`: thay bằng giao diện mới (quick add, 2 section, modal).
- Kiểm chứng: `pnpm build` ở thư mục gốc.

## TODO
- [ ] G1: Tạo `src/types/task.ts`.
- [ ] G2: Ghi đè `src/App.vue` (script + template, có mốc NEXT_SECTION nếu cần).
- [ ] G3: Ghi phần `<style scoped>` còn lại của App.vue.
- [ ] G4: Chạy `pnpm build`, rà lỗi nếu có.
