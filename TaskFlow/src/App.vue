<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import type {
  AppInfo,
  CommandError,
  DeviceProfile,
  Task,
  TaskWeight,
  TeamFolder,
  TeamMember,
} from './types/task';

const WEIGHT_OPTIONS: { value: TaskWeight; label: string }[] = [
  { value: 'low', label: 'Thấp' },
  { value: 'medium', label: 'Trung bình' },
  { value: 'high', label: 'Cao' },
];

const tasks = ref<Task[]>([]);
const folders = ref<TeamFolder[]>([]);
const activeFolderId = ref<string>('personal');
const folderMembers = ref<TeamMember[]>([]);
const profile = ref<DeviceProfile | null>(null);
const osLabel = ref<string>('');
const isLoading = ref<boolean>(false);
const isSubmitting = ref<boolean>(false);
const errorMessage = ref<string>('');

const quickTitle = ref<string>('');
const isModalOpen = ref<boolean>(false);
const editingTaskId = ref<string | null>(null);
const draftTitle = ref<string>('');
const draftDescription = ref<string>('');
const draftWeight = ref<TaskWeight>('medium');
const draftDueDate = ref<string>('');
const draftAssigneeId = ref<string>('');
const isDateMenuOpen = ref<boolean>(false);
const isAssigneeMenuOpen = ref<boolean>(false);
const calendarMonth = ref<Date>(new Date());
const modalTitleInputRef = ref<HTMLInputElement | null>(null);
const folderNameInputRef = ref<HTMLInputElement | null>(null);
const joinTicketInputRef = ref<HTMLTextAreaElement | null>(null);

const isFolderModalOpen = ref<boolean>(false);
const newFolderName = ref<string>('');
const isJoinModalOpen = ref<boolean>(false);
const joinTicketInput = ref<string>('');
const isMembersModalOpen = ref<boolean>(false);
const newMemberName = ref<string>('');
const inviteTicket = ref<string>('');
const inviteCopied = ref<boolean>(false);
const isSyncing = ref<boolean>(false);
const syncNotice = ref<string>('');
const isEditingProfile = ref<boolean>(false);
const draftProfileName = ref<string>('');
const availableUpdate = ref<Update | null>(null);
const isUpdatingApp = ref<boolean>(false);
let unlistenTasksUpdated: UnlistenFn | null = null;
let copyResetTimer: ReturnType<typeof setTimeout> | null = null;

const activeFolder = computed<TeamFolder | undefined>(() =>
  folders.value.find((f) => f.id === activeFolderId.value),
);
const isTeamFolder = computed<boolean>(() => Boolean(activeFolder.value && !activeFolder.value.isPersonal));

const pendingTasks = computed<Task[]>(() =>
  tasks.value.filter((task) => !task.completed),
);
const completedTasks = computed<Task[]>(() =>
  tasks.value.filter((task) => task.completed),
);

const todayLabel = computed<string>(() =>
  new Intl.DateTimeFormat('vi-VN', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
  }).format(new Date()),
);

function localIsoDate(offsetDays = 0): string {
  const date = new Date();
  date.setDate(date.getDate() + offsetDays);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

function formatError(err: unknown): string {
  if (typeof err === 'object' && err !== null && 'message' in err) {
    return (err as CommandError).message;
  }
  if (err instanceof Error) {
    return err.message;
  }
  return String(err);
}

function formatTime(epochSecs: string): string {
  const sec = Number(epochSecs);
  if (!Number.isFinite(sec) || sec <= 0) {
    return '';
  }
  return new Intl.DateTimeFormat('vi-VN', {
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(sec * 1000));
}

function formatDueDate(isoDate?: string): string {
  if (!isoDate) {
    return '';
  }
  const today = localIsoDate(0);
  const tomorrow = localIsoDate(1);
  if (isoDate === today) {
    return 'Hôm nay';
  }
  if (isoDate === tomorrow) {
    return 'Ngày mai';
  }
  const parts = isoDate.split('-');
  if (parts.length !== 3) {
    return isoDate;
  }
  const [, month, day] = parts;
  return `${Number(day)} Th${Number(month)}`;
}

function isOverdue(isoDate?: string): boolean {
  if (!isoDate) {
    return false;
  }
  return isoDate < localIsoDate(0);
}

function weightLabel(weight?: TaskWeight): string {
  return WEIGHT_OPTIONS.find((item) => item.value === weight)?.label ?? '';
}

function cycleDraftWeight(): void {
  const order: TaskWeight[] = ['medium', 'high', 'low'];
  const nextIndex = (order.indexOf(draftWeight.value) + 1) % order.length;
  draftWeight.value = order[nextIndex];
}

const WEEKDAY_LABELS = ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'];

interface CalendarDay {
  iso: string;
  day: number;
  inMonth: boolean;
  isToday: boolean;
}

const calendarMonthLabel = computed<string>(() => {
  const month = calendarMonth.value.getMonth() + 1;
  const year = calendarMonth.value.getFullYear();
  return `Tháng ${month}, ${year}`;
});

const calendarDays = computed<CalendarDay[]>(() => {
  const year = calendarMonth.value.getFullYear();
  const month = calendarMonth.value.getMonth();
  const firstOfMonth = new Date(year, month, 1);
  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const startOffset = (firstOfMonth.getDay() + 6) % 7; // Monday = 0
  const totalCells = Math.ceil((startOffset + daysInMonth) / 7) * 7;
  const startDate = new Date(year, month, 1 - startOffset);
  const todayIso = localIsoDate(0);

  const days: CalendarDay[] = [];
  for (let i = 0; i < totalCells; i += 1) {
    const cell = new Date(startDate.getFullYear(), startDate.getMonth(), startDate.getDate() + i);
    const cellYear = cell.getFullYear();
    const cellMonth = String(cell.getMonth() + 1).padStart(2, '0');
    const cellDay = String(cell.getDate()).padStart(2, '0');
    const iso = `${cellYear}-${cellMonth}-${cellDay}`;
    days.push({
      iso,
      day: cell.getDate(),
      inMonth: cell.getMonth() === month,
      isToday: iso === todayIso,
    });
  }
  return days;
});

function toggleDateMenu(): void {
  if (!isDateMenuOpen.value) {
    if (draftDueDate.value) {
      const [y, m] = draftDueDate.value.split('-').map(Number);
      if (y && m) {
        calendarMonth.value = new Date(y, m - 1, 1);
      }
    } else {
      const now = new Date();
      calendarMonth.value = new Date(now.getFullYear(), now.getMonth(), 1);
    }
  }
  isDateMenuOpen.value = !isDateMenuOpen.value;
}

function shiftCalendarMonth(delta: number): void {
  calendarMonth.value = new Date(
    calendarMonth.value.getFullYear(),
    calendarMonth.value.getMonth() + delta,
    1,
  );
}

function pickCalendarDate(iso: string): void {
  draftDueDate.value = iso;
  isDateMenuOpen.value = false;
}

function selectQuickDate(offsetDays: number): void {
  draftDueDate.value = localIsoDate(offsetDays);
  isDateMenuOpen.value = false;
}

function memberInitial(name: string): string {
  const trimmed = name.trim();
  return trimmed ? trimmed.charAt(0).toUpperCase() : '?';
}

function memberNameById(id?: string): string {
  if (!id) {
    return '';
  }
  return folderMembers.value.find((m) => m.id === id)?.name ?? '';
}

async function loadFolderData(folderId: string): Promise<void> {
  const [list, members] = await Promise.all([
    invoke<Task[]>('list_tasks', { folderId }),
    invoke<TeamMember[]>('list_folder_members', { folderId }),
  ]);
  tasks.value = list;
  folderMembers.value = members;
}

async function loadInitialData(): Promise<void> {
  isLoading.value = true;
  errorMessage.value = '';
  try {
    const [info, userProfile, folderList] = await Promise.all([
      invoke<AppInfo>('get_app_info'),
      invoke<DeviceProfile>('get_profile'),
      invoke<TeamFolder[]>('list_folders'),
    ]);
    osLabel.value = info.os;
    profile.value = userProfile;
    draftProfileName.value = userProfile.name;
    folders.value = folderList;
    if (!folderList.some((f) => f.id === activeFolderId.value) && folderList.length > 0) {
      activeFolderId.value = folderList[0].id;
    }
    await loadFolderData(activeFolderId.value);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isLoading.value = false;
  }
}

async function switchFolder(folderId: string): Promise<void> {
  if (folderId === activeFolderId.value) {
    return;
  }
  activeFolderId.value = folderId;
  inviteTicket.value = '';
  inviteCopied.value = false;
  syncNotice.value = '';
  errorMessage.value = '';
  try {
    await loadFolderData(folderId);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  }
}

async function handleCreateInviteTicket(): Promise<void> {
  if (!isTeamFolder.value || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  inviteCopied.value = false;
  try {
    const ticket = await invoke<string>('create_invite_ticket', {
      folderId: activeFolderId.value,
    });
    inviteTicket.value = ticket;
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(ticket);
      inviteCopied.value = true;
      if (copyResetTimer) {
        clearTimeout(copyResetTimer);
      }
      copyResetTimer = setTimeout(() => {
        inviteCopied.value = false;
      }, 2500);
    }
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

async function handleJoinByTicket(): Promise<void> {
  const ticket = joinTicketInput.value.trim();
  if (!ticket || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  try {
    const joined = await invoke<TeamFolder>('join_folder_by_ticket', { ticket });
    if (!folders.value.some((f) => f.id === joined.id)) {
      folders.value = [...folders.value, joined];
    }
    joinTicketInput.value = '';
    isJoinModalOpen.value = false;
    activeFolderId.value = joined.id;
    await loadFolderData(joined.id);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

async function handleSyncNow(): Promise<void> {
  if (!isTeamFolder.value || isSyncing.value) {
    return;
  }
  isSyncing.value = true;
  syncNotice.value = '';
  errorMessage.value = '';
  try {
    const count = await invoke<number>('sync_folder', {
      folderId: activeFolderId.value,
    });
    await loadFolderData(activeFolderId.value);
    syncNotice.value = count > 0 ? `Đã đồng bộ (${count} thiết bị)` : 'Chưa có thiết bị online';
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSyncing.value = false;
  }
}

function openCreateFolderModal(): void {
  isFolderModalOpen.value = true;
  void nextTick(() => folderNameInputRef.value?.focus());
}

function openJoinFolderModal(): void {
  isJoinModalOpen.value = true;
  void nextTick(() => joinTicketInputRef.value?.focus());
}

async function handleCreateFolder(): Promise<void> {
  const name = newFolderName.value.trim();
  if (!name || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  try {
    const created = await invoke<TeamFolder>('create_folder', { name });
    folders.value = [...folders.value, created];
    newFolderName.value = '';
    isFolderModalOpen.value = false;
    await switchFolder(created.id);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

async function handleAddMember(): Promise<void> {
  const name = newMemberName.value.trim();
  if (!name || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  try {
    const created = await invoke<TeamMember>('add_folder_member', {
      folderId: activeFolderId.value,
      name,
    });
    folderMembers.value = [...folderMembers.value, created];
    newMemberName.value = '';
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

async function handleSaveProfileName(): Promise<void> {
  const name = draftProfileName.value.trim();
  if (!name) {
    return;
  }
  errorMessage.value = '';
  try {
    const updated = await invoke<DeviceProfile>('update_profile_name', { name });
    profile.value = updated;
    isEditingProfile.value = false;
    await loadFolderData(activeFolderId.value);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  }
}

async function handleQuickAdd(): Promise<void> {
  const title = quickTitle.value.trim();
  if (!title || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  try {
    const created = await invoke<Task>('add_task', {
      folderId: activeFolderId.value,
      title,
      description: '',
    });
    tasks.value = [...tasks.value, created];
    quickTitle.value = '';
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

function openCreateModal(): void {
  editingTaskId.value = null;
  draftTitle.value = quickTitle.value.trim();
  draftDescription.value = '';
  draftWeight.value = 'medium';
  draftDueDate.value = '';
  draftAssigneeId.value = '';
  isDateMenuOpen.value = false;
  isAssigneeMenuOpen.value = false;
  isModalOpen.value = true;
  void nextTick(() => modalTitleInputRef.value?.focus());
}

function openEditModal(task: Task): void {
  editingTaskId.value = task.id;
  draftTitle.value = task.title;
  draftDescription.value = task.description;
  draftWeight.value = task.weight ?? 'medium';
  draftDueDate.value = task.dueDate ?? '';
  draftAssigneeId.value = task.assigneeId ?? '';
  isDateMenuOpen.value = false;
  isAssigneeMenuOpen.value = false;
  isModalOpen.value = true;
  void nextTick(() => modalTitleInputRef.value?.focus());
}

function closeModal(): void {
  isModalOpen.value = false;
  isDateMenuOpen.value = false;
  isAssigneeMenuOpen.value = false;
  editingTaskId.value = null;
  draftTitle.value = '';
  draftDescription.value = '';
  draftWeight.value = 'medium';
  draftDueDate.value = '';
  draftAssigneeId.value = '';
}

async function handleSaveModal(): Promise<void> {
  const title = draftTitle.value.trim();
  if (!title || isSubmitting.value) {
    return;
  }
  isSubmitting.value = true;
  errorMessage.value = '';
  try {
    if (editingTaskId.value === null) {
      const created = await invoke<Task>('add_task', {
        folderId: activeFolderId.value,
        title,
        description: draftDescription.value.trim(),
        weight: draftWeight.value,
        dueDate: draftDueDate.value.trim() || null,
        assigneeId: draftAssigneeId.value || null,
      });
      tasks.value = [...tasks.value, created];
      quickTitle.value = '';
    } else {
      const updated = await invoke<Task>('update_task', {
        folderId: activeFolderId.value,
        id: editingTaskId.value,
        title,
        description: draftDescription.value.trim(),
        weight: draftWeight.value,
        dueDate: draftDueDate.value.trim() || null,
        assigneeId: draftAssigneeId.value || null,
      });
      tasks.value = tasks.value.map((item) =>
        item.id === updated.id ? updated : item,
      );
    }
    closeModal();
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  } finally {
    isSubmitting.value = false;
  }
}

async function handleToggleTask(taskId: string): Promise<void> {
  errorMessage.value = '';
  try {
    const updated = await invoke<Task>('toggle_task', {
      folderId: activeFolderId.value,
      id: taskId,
    });
    tasks.value = tasks.value.map((item) =>
      item.id === updated.id ? updated : item,
    );
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  }
}

async function handleDeleteTask(taskId: string): Promise<void> {
  errorMessage.value = '';
  try {
    await invoke<void>('delete_task', {
      folderId: activeFolderId.value,
      id: taskId,
    });
    tasks.value = tasks.value.filter((item) => item.id !== taskId);
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
  }
}

function handleGlobalKeydown(event: KeyboardEvent): void {
  if (event.key !== 'Escape') {
    return;
  }
  if (isDateMenuOpen.value || isAssigneeMenuOpen.value) {
    isDateMenuOpen.value = false;
    isAssigneeMenuOpen.value = false;
    return;
  }
  if (isModalOpen.value) {
    closeModal();
    return;
  }
  if (isFolderModalOpen.value) {
    isFolderModalOpen.value = false;
    return;
  }
  if (isJoinModalOpen.value) {
    isJoinModalOpen.value = false;
    return;
  }
  if (isMembersModalOpen.value) {
    isMembersModalOpen.value = false;
    return;
  }
  if (isEditingProfile.value) {
    isEditingProfile.value = false;
  }
}

async function checkForAppUpdate(): Promise<void> {
  try {
    const update = await check();
    if (update) {
      availableUpdate.value = update;
    }
  } catch {
    // Ignore update check failures in dev/offline mode
  }
}

async function handleInstallUpdate(): Promise<void> {
  if (!availableUpdate.value || isUpdatingApp.value) {
    return;
  }
  isUpdatingApp.value = true;
  errorMessage.value = '';
  try {
    await availableUpdate.value.downloadAndInstall();
    await relaunch();
  } catch (err: unknown) {
    errorMessage.value = formatError(err);
    isUpdatingApp.value = false;
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalKeydown);
  void loadInitialData();
  void checkForAppUpdate();
  unlistenTasksUpdated = await listen<string>('tasks-updated', (event) => {
    if (event.payload === activeFolderId.value) {
      void loadFolderData(activeFolderId.value);
    }
  });
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleGlobalKeydown);
  if (copyResetTimer) {
    clearTimeout(copyResetTimer);
  }
  if (unlistenTasksUpdated) {
    unlistenTasksUpdated();
    unlistenTasksUpdated = null;
  }
});
</script>

<template>
  <main class="page">
    <div class="container">
      <header class="header">
        <div class="header-meta">
          <span>{{ todayLabel }}</span>
          <div class="header-badges">
            <button
              v-if="profile && !isEditingProfile"
              type="button"
              class="os-badge profile-btn"
              title="Đổi tên hiển thị của bạn"
              @click="draftProfileName = profile.name; isEditingProfile = true"
            >
              {{ profile.name }}
            </button>
            <form
              v-else-if="isEditingProfile"
              class="profile-edit-inline"
              @submit.prevent="handleSaveProfileName"
            >
              <input
                v-model="draftProfileName"
                type="text"
                class="profile-inline-input"
                placeholder="Tên của bạn"
                @keydown.esc="isEditingProfile = false"
              />
              <button type="submit" class="profile-save-btn">Lưu</button>
            </form>
            <span v-if="osLabel" class="os-badge">{{ osLabel }}</span>
          </div>
        </div>

        <div class="folder-bar" role="tablist" aria-label="Danh sách folder">
          <button
            v-for="folder in folders"
            :key="folder.id"
            type="button"
            role="tab"
            class="folder-tab"
            :class="{ active: folder.id === activeFolderId }"
            :aria-selected="folder.id === activeFolderId"
            @click="switchFolder(folder.id)"
          >
            <span class="material-symbols-outlined folder-tab-icon" aria-hidden="true">
              {{ folder.isPersonal ? 'today' : 'group' }}
            </span>
            <span>{{ folder.name }}</span>
          </button>
          <button
            type="button"
            class="folder-tab add-folder-tab"
            @click="openCreateFolderModal"
          >
            <span class="material-symbols-outlined folder-tab-icon" aria-hidden="true">
              create_new_folder
            </span>
            <span>Tạo folder team</span>
          </button>
          <button
            type="button"
            class="folder-tab add-folder-tab"
            @click="openJoinFolderModal"
          >
            <span class="material-symbols-outlined folder-tab-icon" aria-hidden="true">
              link
            </span>
            <span>Tham gia team</span>
          </button>
        </div>

        <div class="title-row">
          <h1 class="title">
            {{ isTeamFolder ? activeFolder?.name : 'Hôm nay' }}
          </h1>
          <div v-if="isTeamFolder" class="team-header-actions">
            <span v-if="syncNotice" class="sync-notice">{{ syncNotice }}</span>
            <button
              type="button"
              class="ghost-action-btn"
              :disabled="isSyncing"
              @click="handleSyncNow"
            >
              <span class="material-symbols-outlined" aria-hidden="true">sync</span>
              <span>{{ isSyncing ? 'Đang đồng bộ...' : 'Đồng bộ' }}</span>
            </button>
            <button
              type="button"
              class="ghost-action-btn"
              @click="isMembersModalOpen = true"
            >
              <span class="material-symbols-outlined" aria-hidden="true">group</span>
              <span class="tabular-nums">{{ folderMembers.length }} thành viên</span>
            </button>
          </div>
        </div>
        <p class="subtitle">
          {{
            isTeamFolder
              ? 'Không gian làm việc nhóm — giao việc và theo dõi tiến độ cùng nhau.'
              : 'Tập trung vào những điều quan trọng nhất. Giữ tâm trí rõ ràng và nhẹ nhàng.'
          }}
        </p>
      </header>

      <div v-if="availableUpdate" class="update-banner">
        <span class="update-text">
          Có bản cập nhật mới <strong>v{{ availableUpdate.version }}</strong>
        </span>
        <div class="error-actions">
          <button
            type="button"
            class="btn-primary update-btn"
            :disabled="isUpdatingApp"
            @click="handleInstallUpdate"
          >
            {{ isUpdatingApp ? 'Đang cập nhật...' : 'Cập nhật ngay' }}
          </button>
          <button
            type="button"
            class="icon-btn"
            aria-label="Ẩn thông báo cập nhật"
            @click="availableUpdate = null"
          >
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>
      </div>

      <div v-if="errorMessage" class="error-banner" role="alert">
        <span class="error-text">{{ errorMessage }}</span>
        <div class="error-actions">
          <button type="button" class="retry-btn" @click="loadInitialData">
            Thử lại
          </button>
          <button
            type="button"
            class="icon-btn"
            aria-label="Đóng thông báo lỗi"
            @click="errorMessage = ''"
          >
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>
      </div>

      <section class="quick-add" aria-label="Thêm nhanh nhiệm vụ">
        <div class="quick-add-row">
          <span class="material-symbols-outlined add-icon" aria-hidden="true">add</span>
          <input
            v-model="quickTitle"
            type="text"
            class="quick-input"
            placeholder="Thêm nhiệm vụ mới... gõ và nhấn Enter"
            aria-label="Tên nhiệm vụ mới"
            :disabled="isSubmitting"
            @keydown.enter.prevent="handleQuickAdd"
          />
          <button
            type="button"
            class="detail-btn"
            title="Mở cửa sổ chi tiết"
            @click="openCreateModal"
          >
            Chi tiết
          </button>
        </div>
        <div class="divider" />
      </section>

      <div v-if="isLoading" class="skeleton-list" aria-label="Đang tải nhiệm vụ">
        <div v-for="idx in 3" :key="idx" class="skeleton-row">
          <span class="skeleton-circle" />
          <span class="skeleton-line" />
        </div>
      </div>

      <div v-else class="sections">
        <section>
          <div class="section-head">
            <h2>Cần làm</h2>
            <span class="tabular-nums">{{ pendingTasks.length }} việc</span>
          </div>

          <div v-if="pendingTasks.length === 0" class="empty-state">
            <p class="empty-text">Chưa có việc cần làm. Gõ ở trên để thêm nhanh hoặc bấm Chi tiết.</p>
          </div>

          <div v-else class="task-list">
            <div v-for="task in pendingTasks" :key="task.id" class="task-row">
              <div class="task-main">
                <button
                  type="button"
                  class="check-circle"
                  :aria-label="`Hoàn thành ${task.title}`"
                  @click="handleToggleTask(task.id)"
                />
                <button
                  type="button"
                  class="task-text"
                  @click="openEditModal(task)"
                >
                  <span class="task-title">{{ task.title }}</span>
                  <span v-if="task.description" class="task-desc">
                    {{ task.description }}
                  </span>
                </button>
              </div>

              <div class="task-meta-actions">
                <span
                  v-if="task.assigneeName || memberNameById(task.assigneeId)"
                  class="meta-tag assignee-tag"
                >
                  @{{ task.assigneeName || memberNameById(task.assigneeId) }}
                </span>
                <span
                  v-if="task.weight && task.weight !== 'medium'"
                  class="meta-tag"
                  :class="`weight-${task.weight}`"
                >
                  {{ weightLabel(task.weight) }}
                </span>
                <span
                  v-if="task.dueDate"
                  class="meta-tag tabular-nums"
                  :class="{ overdue: isOverdue(task.dueDate) }"
                >
                  {{ formatDueDate(task.dueDate) }}
                </span>
                <span v-else-if="formatTime(task.createdAt)" class="task-time tabular-nums">
                  {{ formatTime(task.createdAt) }}
                </span>

                <div class="row-buttons">
                  <button
                    type="button"
                    class="icon-btn row-action"
                    :aria-label="`Chỉnh sửa ${task.title}`"
                    title="Chỉnh sửa"
                    @click="openEditModal(task)"
                  >
                    <span class="material-symbols-outlined">edit</span>
                  </button>
                  <button
                    type="button"
                    class="icon-btn row-action danger"
                    :aria-label="`Xóa ${task.title}`"
                    title="Xóa"
                    @click="handleDeleteTask(task.id)"
                  >
                    <span class="material-symbols-outlined">delete</span>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </section>

        <section v-if="completedTasks.length > 0" class="completed-section">
          <div class="section-head">
            <h2 class="muted">Đã hoàn thành</h2>
            <span class="tabular-nums">{{ completedTasks.length }} việc</span>
          </div>

          <div class="task-list completed-list">
            <div v-for="task in completedTasks" :key="task.id" class="task-row">
              <div class="task-main">
                <button
                  type="button"
                  class="check-circle checked"
                  :aria-label="`Bỏ hoàn thành ${task.title}`"
                  @click="handleToggleTask(task.id)"
                >
                  <span class="material-symbols-outlined">check</span>
                </button>
                <button
                  type="button"
                  class="task-text"
                  @click="openEditModal(task)"
                >
                  <span class="task-title done">{{ task.title }}</span>
                </button>
              </div>

              <div class="task-meta-actions">
                <span
                  v-if="formatTime(task.updatedAt ?? task.createdAt)"
                  class="task-time tabular-nums"
                >
                  {{ formatTime(task.updatedAt ?? task.createdAt) }}
                </span>
                <div class="row-buttons">
                  <button
                    type="button"
                    class="icon-btn row-action danger"
                    :aria-label="`Xóa ${task.title}`"
                    title="Xóa"
                    @click="handleDeleteTask(task.id)"
                  >
                    <span class="material-symbols-outlined">delete</span>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>

    <div
      v-if="isModalOpen"
      class="modal-backdrop"
      @click.self="closeModal"
      @keydown.esc="closeModal"
    >
      <div
        class="modal-card"
        role="dialog"
        aria-modal="true"
        :aria-label="editingTaskId ? 'Chỉnh sửa nhiệm vụ' : 'Thêm nhiệm vụ mới'"
      >
        <div class="modal-top">
          <div class="modal-badge">
            <span class="material-symbols-outlined" aria-hidden="true">task_alt</span>
            <span>{{ editingTaskId ? 'Chỉnh sửa nhiệm vụ' : 'Thêm nhiệm vụ mới' }}</span>
          </div>
          <button
            type="button"
            class="icon-btn"
            aria-label="Đóng hộp thoại"
            @click="closeModal"
          >
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>

        <input
          ref="modalTitleInputRef"
          v-model="draftTitle"
          type="text"
          class="modal-title-input"
          placeholder="Tên nhiệm vụ..."
          aria-label="Tên nhiệm vụ"
          @keydown.enter.prevent="handleSaveModal"
        />

        <textarea
          v-model="draftDescription"
          class="modal-desc-input"
          placeholder="Thêm ghi chú, mô tả chi tiết..."
          aria-label="Mô tả chi tiết"
          rows="3"
        />

        <div class="modal-chips-row">
          <div class="date-chip-wrap">
            <button
              type="button"
              class="chip-btn"
              :class="{ active: Boolean(draftDueDate) }"
              @click="toggleDateMenu"
            >
              <span class="material-symbols-outlined chip-icon" aria-hidden="true">
                calendar_today
              </span>
              <span>{{ draftDueDate ? formatDueDate(draftDueDate) : 'Hạn chót' }}</span>
              <span
                v-if="draftDueDate"
                role="button"
                tabindex="0"
                class="chip-clear"
                aria-label="Xóa hạn chót"
                title="Xóa hạn chót"
                @click.stop="draftDueDate = ''; isDateMenuOpen = false"
                @keydown.enter.stop.prevent="draftDueDate = ''; isDateMenuOpen = false"
              >
                <span class="material-symbols-outlined">close</span>
              </span>
            </button>

            <div v-if="isDateMenuOpen" class="date-popover" role="dialog" aria-label="Chọn ngày hạn chót">
              <div class="date-quick-row">
                <button type="button" class="quick-date-pill" @click="selectQuickDate(0)">
                  Hôm nay
                </button>
                <button type="button" class="quick-date-pill" @click="selectQuickDate(1)">
                  Ngày mai
                </button>
                <button type="button" class="quick-date-pill" @click="selectQuickDate(7)">
                  Tuần sau
                </button>
              </div>

              <div class="date-popover-divider" />

              <div class="calendar-head">
                <span class="calendar-month">{{ calendarMonthLabel }}</span>
                <div class="calendar-nav">
                  <button
                    type="button"
                    class="icon-btn"
                    aria-label="Tháng trước"
                    @click="shiftCalendarMonth(-1)"
                  >
                    <span class="material-symbols-outlined">chevron_left</span>
                  </button>
                  <button
                    type="button"
                    class="icon-btn"
                    aria-label="Tháng sau"
                    @click="shiftCalendarMonth(1)"
                  >
                    <span class="material-symbols-outlined">chevron_right</span>
                  </button>
                </div>
              </div>

              <div class="calendar-grid calendar-weekdays">
                <span v-for="dayName in WEEKDAY_LABELS" :key="dayName" class="weekday-cell">
                  {{ dayName }}
                </span>
              </div>

              <div class="calendar-grid">
                <button
                  v-for="cell in calendarDays"
                  :key="cell.iso"
                  type="button"
                  class="day-cell tabular-nums"
                  :class="{
                    muted: !cell.inMonth,
                    today: cell.isToday,
                    selected: draftDueDate === cell.iso,
                  }"
                  @click="pickCalendarDate(cell.iso)"
                >
                  {{ cell.day }}
                </button>
              </div>
            </div>
          </div>

          <button
            type="button"
            class="chip-btn"
            :class="`weight-chip-${draftWeight}`"
            title="Nhấn để đổi độ ưu tiên"
            @click="cycleDraftWeight"
          >
            <span class="material-symbols-outlined chip-icon" aria-hidden="true">
              flag
            </span>
            <span>{{ weightLabel(draftWeight) }}</span>
          </button>

          <div v-if="isTeamFolder" class="date-chip-wrap">
            <button
              type="button"
              class="chip-btn"
              :class="{ active: Boolean(draftAssigneeId) }"
              @click="isAssigneeMenuOpen = !isAssigneeMenuOpen; isDateMenuOpen = false"
            >
              <span class="material-symbols-outlined chip-icon" aria-hidden="true">
                person
              </span>
              <span>
                {{ draftAssigneeId ? memberNameById(draftAssigneeId) : 'Giao cho' }}
              </span>
              <span
                v-if="draftAssigneeId"
                role="button"
                tabindex="0"
                class="chip-clear"
                aria-label="Bỏ phân công"
                title="Bỏ phân công"
                @click.stop="draftAssigneeId = ''; isAssigneeMenuOpen = false"
                @keydown.enter.stop.prevent="draftAssigneeId = ''; isAssigneeMenuOpen = false"
              >
                <span class="material-symbols-outlined">close</span>
              </span>
            </button>

            <div
              v-if="isAssigneeMenuOpen"
              class="date-popover assignee-popover"
              role="menu"
              aria-label="Chọn người thực hiện"
            >
              <button
                v-for="member in folderMembers"
                :key="member.id"
                type="button"
                class="date-option"
                :class="{ selected: draftAssigneeId === member.id }"
                @click="draftAssigneeId = member.id; isAssigneeMenuOpen = false"
              >
                <span>{{ member.name }}</span>
                <span v-if="member.id === profile?.id" class="date-option-sub">Bạn</span>
              </button>
              <div v-if="folderMembers.length === 0" class="empty-assignee-hint">
                Chưa có thành viên nào
              </div>
            </div>
          </div>
        </div>

        <div class="modal-footer">
          <span class="hint">
            Nhấn <kbd>Enter ↵</kbd> để lưu
          </span>
          <div class="modal-buttons">
            <button type="button" class="btn-ghost" @click="closeModal">
              Hủy
            </button>
            <button
              type="button"
              class="btn-primary"
              :disabled="!draftTitle.trim() || isSubmitting"
              @click="handleSaveModal"
            >
              {{ editingTaskId ? 'Lưu thay đổi' : 'Tạo nhiệm vụ' }}
            </button>
          </div>
        </div>
      </div>
    </div>
    <div
      v-if="isFolderModalOpen"
      class="modal-backdrop"
      @click.self="isFolderModalOpen = false"
    >
      <div class="modal-card modal-compact" role="dialog" aria-modal="true" aria-label="Tạo folder team">
        <div class="modal-top">
          <div class="modal-badge">
            <span class="material-symbols-outlined" aria-hidden="true">create_new_folder</span>
            <span>Tạo folder team</span>
          </div>
          <button type="button" class="icon-btn" aria-label="Đóng" @click="isFolderModalOpen = false">
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>
        <input
          ref="folderNameInputRef"
          v-model="newFolderName"
          type="text"
          class="modal-title-input"
          placeholder="Tên folder..."
          @keydown.enter.prevent="handleCreateFolder"
        />
        <div class="modal-footer">
          <span class="hint">
            Nhấn <kbd>Enter ↵</kbd> để tạo
          </span>
          <div class="modal-buttons">
            <button type="button" class="btn-ghost" @click="isFolderModalOpen = false">Hủy</button>
            <button
              type="button"
              class="btn-primary"
              :disabled="!newFolderName.trim() || isSubmitting"
              @click="handleCreateFolder"
            >
              Tạo folder
            </button>
          </div>
        </div>
      </div>
    </div>

    <div
      v-if="isMembersModalOpen"
      class="modal-backdrop"
      @click.self="isMembersModalOpen = false"
    >
      <div class="modal-card modal-compact" role="dialog" aria-modal="true" aria-label="Thành viên folder">
        <div class="modal-top">
          <div class="modal-badge">
            <span class="material-symbols-outlined" aria-hidden="true">group</span>
            <span>Thành viên — {{ activeFolder?.name }}</span>
          </div>
          <button type="button" class="icon-btn" aria-label="Đóng" @click="isMembersModalOpen = false">
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>

        <div class="invite-row">
          <div class="invite-copy-col">
            <span class="invite-title">Mời qua P2P Internet</span>
            <span class="invite-desc">
              Sao chép mã mời gửi cho đồng đội tham gia folder
            </span>
          </div>
          <button
            type="button"
            class="btn-primary invite-copy-btn"
            :disabled="isSubmitting"
            @click="handleCreateInviteTicket"
          >
            <span class="material-symbols-outlined" aria-hidden="true">
              {{ inviteCopied ? 'check' : 'content_copy' }}
            </span>
            <span>{{ inviteCopied ? 'Đã sao chép' : 'Sao chép mã mời' }}</span>
          </button>
        </div>

        <div class="members-section">
          <div class="members-section-head">
            <span>Thành viên</span>
            <span class="tabular-nums">{{ folderMembers.length }}</span>
          </div>

          <div class="members-list">
            <div v-for="member in folderMembers" :key="member.id" class="member-row">
              <div class="member-info">
                <span class="member-avatar" aria-hidden="true">{{ memberInitial(member.name) }}</span>
                <span class="member-name">{{ member.name }}</span>
              </div>
              <span v-if="member.id === profile?.id" class="member-you-label">Bạn</span>
            </div>
          </div>
        </div>

        <form class="member-add-row" @submit.prevent="handleAddMember">
          <span class="material-symbols-outlined member-add-icon" aria-hidden="true">
            person_add
          </span>
          <input
            v-model="newMemberName"
            type="text"
            class="member-input"
            placeholder="Thêm tên thành viên để phân công..."
          />
          <button
            type="submit"
            class="btn-ghost"
            :disabled="!newMemberName.trim() || isSubmitting"
          >
            Thêm
          </button>
        </form>
      </div>
    </div>

    <div
      v-if="isJoinModalOpen"
      class="modal-backdrop"
      @click.self="isJoinModalOpen = false"
    >
      <div class="modal-card modal-compact" role="dialog" aria-modal="true" aria-label="Tham gia folder team">
        <div class="modal-top">
          <div class="modal-badge">
            <span class="material-symbols-outlined" aria-hidden="true">link</span>
            <span>Tham gia folder team</span>
          </div>
          <button type="button" class="icon-btn" aria-label="Đóng" @click="isJoinModalOpen = false">
            <span class="material-symbols-outlined">close</span>
          </button>
        </div>
        <textarea
          ref="joinTicketInputRef"
          v-model="joinTicketInput"
          rows="3"
          class="modal-desc-input join-ticket-input"
          placeholder="Dán mã mời P2P (tf1:...) từ đồng đội..."
        />
        <div class="modal-footer">
          <span class="hint">Đồng bộ trực tiếp qua Internet</span>
          <div class="modal-buttons">
            <button type="button" class="btn-ghost" @click="isJoinModalOpen = false">Hủy</button>
            <button
              type="button"
              class="btn-primary"
              :disabled="!joinTicketInput.trim() || isSubmitting"
              @click="handleJoinByTicket"
            >
              {{ isSubmitting ? 'Đang kết nối...' : 'Tham gia' }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </main>
</template>

<style scoped>
.tabular-nums {
  font-variant-numeric: tabular-nums;
}

.page {
  min-height: 100vh;
  background: var(--canvas);
  color: var(--ink-primary);
  font-size: 0.875rem;
  line-height: 1.45;
}

.container {
  max-width: 48rem;
  margin: 0 auto;
  padding: var(--space-12) var(--space-6);
}

.header {
  margin-bottom: var(--space-6);
}

.header-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
  font-size: 0.75rem;
  font-weight: 500;
  color: var(--ink-secondary);
  text-transform: uppercase;
  letter-spacing: 0.04em;
  margin-bottom: var(--space-1);
}

.header-badges {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
}

.os-badge {
  background: var(--surface-subtle);
  padding: var(--space-1) var(--space-2);
  border-radius: var(--radius-md);
  font-size: 0.6875rem;
}

.profile-btn {
  border: none;
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.6875rem;
  font-weight: 500;
  text-transform: none;
  letter-spacing: 0;
  cursor: pointer;
}

.profile-btn:hover {
  background: var(--surface-hover);
  color: var(--ink-primary);
}

.profile-edit-inline {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
}

.profile-inline-input {
  border: 1px solid var(--border-control);
  border-radius: var(--radius-sm);
  background: var(--card);
  color: var(--ink-primary);
  font: inherit;
  font-size: 0.75rem;
  text-transform: none;
  padding: 0.125rem var(--space-2);
  width: 7.5rem;
}

.profile-save-btn {
  border: none;
  background: var(--brand);
  color: var(--brand-foreground);
  font: inherit;
  font-size: 0.6875rem;
  padding: 0.125rem var(--space-2);
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.folder-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
  margin: var(--space-3) 0;
}

.folder-tab {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  border: 1px solid transparent;
  background: transparent;
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  padding: var(--space-1) var(--space-3);
  border-radius: var(--radius-full);
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.folder-tab:hover {
  background: var(--surface-subtle);
  color: var(--ink-primary);
}

.folder-tab.active {
  background: var(--surface-hover);
  color: var(--ink-primary);
  font-weight: 600;
}

.add-folder-tab {
  color: var(--ink-muted);
}

.folder-tab-icon {
  font-size: 0.9375rem;
}

.title-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
}

.team-header-actions {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  flex-wrap: wrap;
}

.ghost-action-btn {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  border: none;
  background: transparent;
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  padding: var(--space-1) var(--space-2);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.ghost-action-btn:hover:not(:disabled) {
  background: var(--surface-subtle);
  color: var(--ink-primary);
}

.ghost-action-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.ghost-action-btn .material-symbols-outlined {
  font-size: 0.9375rem;
}

.sync-notice {
  font-size: 0.75rem;
  color: var(--ink-muted);
  margin-right: var(--space-1);
}

.invite-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-3) 0;
  border-top: 1px solid var(--border-hairline);
  border-bottom: 1px solid var(--border-hairline);
}

.invite-copy-col {
  display: flex;
  flex-direction: column;
  gap: 0.125rem;
  min-width: 0;
}

.invite-title {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--ink-primary);
}

.invite-desc {
  font-size: 0.75rem;
  color: var(--ink-muted);
  line-height: 1.4;
}

.invite-copy-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-1);
  flex-shrink: 0;
  font-size: 0.75rem;
  padding: var(--space-2) var(--space-3);
}

.invite-copy-btn .material-symbols-outlined {
  font-size: 0.9375rem;
}

.invite-ticket-output {
  width: 100%;
  border: 1px solid var(--border-control);
  border-radius: var(--radius-md);
  background: var(--card);
  color: var(--ink-primary);
  font-family: ui-monospace, monospace;
  font-size: 0.75rem;
  line-height: 1.4;
  padding: var(--space-2);
  resize: none;
}

.title {
  margin: 0;
  font-size: 1.875rem;
  line-height: 2.375rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  color: var(--brand);
}

.subtitle {
  margin: var(--space-1) 0 0;
  color: var(--ink-secondary);
}

.update-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  background: var(--surface-subtle);
  border: 1px solid var(--border-hairline);
  color: var(--ink-primary);
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-lg);
  margin-bottom: var(--space-4);
  font-size: 0.8125rem;
}

.update-text {
  min-width: 0;
}

.update-btn {
  font-size: 0.75rem;
  padding: var(--space-1) var(--space-3);
}

.error-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  background: var(--signal-danger-bg);
  color: var(--signal-danger-ink);
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-lg);
  margin-bottom: var(--space-4);
  font-size: 0.8125rem;
}

.error-text {
  min-width: 0;
  word-break: break-word;
}

.error-actions {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-shrink: 0;
}

.retry-btn {
  border: 1px solid currentColor;
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  padding: var(--space-1) var(--space-2);
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.quick-add {
  margin-bottom: var(--space-6);
}

.quick-add-row {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2);
  border-radius: var(--radius-lg);
  transition: background-color 0.15s ease;
}

.quick-add-row:hover,
.quick-add-row:focus-within {
  background: var(--surface-subtle);
}

.add-icon {
  font-size: 1.25rem;
  color: var(--ink-muted);
  flex-shrink: 0;
}

.quick-input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  outline: none;
  font: inherit;
  color: var(--ink-primary);
}

.quick-input::placeholder {
  color: var(--ink-muted);
}

.detail-btn {
  border: 1px solid var(--border-control);
  background: var(--card);
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  padding: var(--space-1) var(--space-3);
  border-radius: var(--radius-md);
  cursor: pointer;
  flex-shrink: 0;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.detail-btn:hover {
  background: var(--surface-hover);
  color: var(--ink-primary);
}

.divider {
  height: 1px;
  background: var(--border-hairline);
  margin-top: var(--space-1);
}

.skeleton-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.skeleton-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-2);
}

.skeleton-circle {
  width: 1rem;
  height: 1rem;
  border-radius: var(--radius-full);
  background: var(--surface-hover);
  flex-shrink: 0;
}

.skeleton-line {
  height: 0.875rem;
  width: 60%;
  border-radius: var(--radius-sm);
  background: var(--surface-hover);
}

.sections {
  display: flex;
  flex-direction: column;
  gap: var(--space-6);
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: var(--space-2);
  margin-bottom: var(--space-1);
}

.section-head h2 {
  margin: 0;
  font-size: 0.75rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--brand);
}

.section-head h2.muted {
  color: var(--ink-secondary);
}

.section-head span {
  font-size: 0.6875rem;
  font-weight: 600;
  color: var(--ink-muted);
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--space-3);
  padding: var(--space-6) var(--space-2);
}

.empty-text {
  margin: 0;
  color: var(--ink-muted);
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 0.125rem;
}

.completed-list {
  opacity: 0.7;
  transition: opacity 0.15s ease;
}

.completed-list:hover {
  opacity: 0.95;
}

.task-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-2);
  border-radius: var(--radius-lg);
  transition: background-color 0.15s ease;
}

.task-row:hover {
  background: var(--surface-subtle);
}

.task-main {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  min-width: 0;
  flex: 1;
}

.check-circle {
  width: 1rem;
  height: 1rem;
  border-radius: var(--radius-full);
  border: 1.5px solid var(--ink-muted);
  background: transparent;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  cursor: pointer;
  padding: 0;
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.check-circle:hover {
  border-color: var(--brand);
}

.check-circle.checked {
  background: var(--brand);
  border-color: var(--brand);
  color: var(--brand-foreground);
}

.check-circle.checked .material-symbols-outlined {
  font-size: 0.75rem;
}

.task-text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  text-align: left;
  min-width: 0;
  flex: 1;
  border: none;
  background: transparent;
  padding: 0;
  font: inherit;
  cursor: pointer;
}

.task-title {
  color: var(--ink-primary);
  max-width: 100%;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.task-title.done {
  color: var(--ink-secondary);
  text-decoration: line-through;
}

.task-desc {
  font-size: 0.75rem;
  color: var(--ink-muted);
  max-width: 100%;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.task-meta-actions {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-shrink: 0;
}

.meta-tag {
  font-size: 0.75rem;
  font-weight: 500;
  color: var(--ink-secondary);
  white-space: nowrap;
}

.meta-tag.overdue,
.meta-tag.weight-high {
  color: var(--signal-danger);
}

.meta-tag.weight-low {
  color: var(--ink-muted);
}

.meta-tag.assignee-tag {
  background: var(--surface-subtle);
  color: var(--ink-secondary);
  padding: 0.125rem var(--space-2);
  border-radius: var(--radius-full);
}

.task-time {
  font-size: 0.75rem;
  color: var(--ink-muted);
  white-space: nowrap;
}

.row-buttons {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
}

.icon-btn {
  border: none;
  background: transparent;
  color: var(--ink-muted);
  padding: var(--space-1);
  border-radius: var(--radius-md);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease, opacity 0.15s ease;
}

.icon-btn:hover {
  background: var(--surface-hover);
  color: var(--ink-primary);
}

.icon-btn.danger:hover {
  color: var(--signal-danger);
}

.icon-btn .material-symbols-outlined {
  font-size: 1.125rem;
}

.row-action {
  opacity: 0;
}

.task-row:hover .row-action,
.task-row:focus-within .row-action {
  opacity: 1;
}

/* Modal */
.modal-backdrop {
  position: fixed;
  inset: 0;
  background: var(--backdrop-scrim);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--space-4);
  z-index: 50;
}

.modal-card {
  width: 100%;
  max-width: 34rem;
  background: var(--card);
  border: 1px solid var(--border-hairline);
  border-radius: var(--radius-xl);
  box-shadow: var(--shadow-modal);
  padding: var(--space-6);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.modal-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.modal-badge {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  font-size: 0.6875rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--ink-secondary);
}

.modal-badge .material-symbols-outlined {
  font-size: 1rem;
}

.modal-title-input {
  border: none;
  outline: none;
  background: transparent;
  font: inherit;
  font-size: 1.25rem;
  line-height: 1.625rem;
  font-weight: 600;
  color: var(--ink-primary);
}

.modal-title-input::placeholder,
.modal-desc-input::placeholder {
  color: var(--ink-muted);
}

.modal-desc-input {
  border: none;
  outline: none;
  background: transparent;
  font: inherit;
  color: var(--ink-primary);
  resize: none;
  line-height: 1.5;
}

.modal-chips-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  padding-top: var(--space-3);
  border-top: 1px solid var(--border-hairline);
}

.date-chip-wrap {
  position: relative;
}

.chip-btn {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  border: 1px solid var(--border-control);
  border-radius: var(--radius-md);
  background: var(--card);
  color: var(--ink-secondary);
  padding: var(--space-1) var(--space-3);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}

.chip-btn:hover,
.chip-btn.active {
  background: var(--surface-subtle);
  color: var(--ink-primary);
}

.chip-icon {
  font-size: 0.9375rem;
  color: var(--ink-muted);
}

.chip-btn.weight-chip-high {
  color: var(--signal-danger);
  border-color: var(--signal-danger-bg);
}

.chip-btn.weight-chip-high .chip-icon {
  color: var(--signal-danger);
}

.chip-btn.weight-chip-medium {
  color: var(--signal-info);
}

.chip-btn.weight-chip-medium .chip-icon {
  color: var(--signal-info);
}

.chip-btn.weight-chip-low {
  color: var(--ink-muted);
}

.chip-btn.weight-chip-low .chip-icon {
  color: var(--ink-muted);
}

.chip-clear {
  display: inline-flex;
  align-items: center;
  margin-left: 0.125rem;
  color: var(--ink-muted);
  border-radius: var(--radius-sm);
}

.chip-clear:hover {
  color: var(--ink-primary);
}

.chip-clear .material-symbols-outlined {
  font-size: 0.875rem;
}

.date-popover {
  position: absolute;
  bottom: calc(100% + var(--space-2));
  left: 0;
  width: 14.5rem;
  background: var(--card);
  border: 1px solid var(--border-hairline);
  border-radius: var(--radius-xl);
  box-shadow: var(--shadow-modal);
  padding: var(--space-2);
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  z-index: 60;
}

.date-quick-row {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: var(--space-1);
}

.quick-date-pill {
  border: 1px solid var(--border-hairline);
  background: var(--surface-subtle);
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.6875rem;
  font-weight: 500;
  padding: var(--space-1) var(--space-1);
  border-radius: var(--radius-md);
  cursor: pointer;
  white-space: nowrap;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.quick-date-pill:hover {
  background: var(--surface-hover);
  color: var(--ink-primary);
}

.date-popover-divider {
  height: 1px;
  background: var(--border-hairline);
}

.calendar-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 var(--space-1);
}

.calendar-month {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--ink-primary);
}

.calendar-nav {
  display: inline-flex;
  align-items: center;
  gap: 0.125rem;
}

.calendar-nav .icon-btn {
  padding: 0.125rem;
}

.calendar-nav .icon-btn .material-symbols-outlined {
  font-size: 1rem;
}

.calendar-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 0.125rem;
}

.weekday-cell {
  text-align: center;
  font-size: 0.6875rem;
  font-weight: 600;
  color: var(--ink-muted);
  padding: var(--space-1) 0;
}

.day-cell {
  border: none;
  background: transparent;
  color: var(--ink-primary);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  height: 1.625rem;
  border-radius: var(--radius-md);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background-color 0.12s ease, color 0.12s ease;
}

.day-cell:hover {
  background: var(--surface-subtle);
}

.day-cell.muted {
  color: var(--ink-muted);
  opacity: 0.5;
}

.day-cell.today:not(.selected) {
  box-shadow: inset 0 0 0 1px var(--border-control);
  font-weight: 600;
}

.day-cell.selected {
  background: var(--brand);
  color: var(--brand-foreground);
  font-weight: 600;
}

.assignee-popover {
  width: 13rem;
  padding: var(--space-1);
  gap: 0.125rem;
}

.date-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
  width: 100%;
  border: none;
  background: transparent;
  color: var(--ink-primary);
  font: inherit;
  font-size: 0.75rem;
  font-weight: 500;
  padding: var(--space-2);
  border-radius: var(--radius-md);
  cursor: pointer;
  text-align: left;
}

.date-option:hover,
.date-option.selected {
  background: var(--surface-subtle);
}

.date-option-sub {
  color: var(--ink-muted);
  font-size: 0.6875rem;
}

.empty-assignee-hint {
  font-size: 0.75rem;
  color: var(--ink-muted);
  padding: var(--space-2);
}

.modal-compact {
  max-width: 30rem;
}

.join-ticket-input {
  font-family: ui-monospace, monospace;
  font-size: 0.8125rem;
}

.members-section {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.members-section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.6875rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--ink-muted);
}

.members-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  max-height: 11rem;
  overflow-y: auto;
}

.member-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-2) var(--space-1);
  border-radius: var(--radius-md);
}

.member-info {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  min-width: 0;
}

.member-avatar {
  width: 1.5rem;
  height: 1.5rem;
  border-radius: var(--radius-full);
  background: var(--surface-subtle);
  color: var(--ink-secondary);
  font-size: 0.6875rem;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.member-name {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--ink-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.member-you-label {
  font-size: 0.75rem;
  color: var(--ink-muted);
}

.member-add-row {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding-top: var(--space-2);
  border-top: 1px solid var(--border-hairline);
}

.member-add-icon {
  font-size: 1rem;
  color: var(--ink-muted);
  flex-shrink: 0;
}

.member-input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  color: var(--ink-primary);
  font: inherit;
  font-size: 0.8125rem;
  padding: 0;
}

.member-input::placeholder {
  color: var(--ink-muted);
}

.modal-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding-top: var(--space-3);
  border-top: 1px solid var(--border-hairline);
}

.hint {
  font-size: 0.6875rem;
  color: var(--ink-muted);
  min-width: 0;
}

.hint kbd {
  padding: 0.125rem var(--space-1);
  border-radius: var(--radius-sm);
  background: var(--surface-hover);
  font-family: ui-monospace, monospace;
  font-size: 0.6875rem;
  color: var(--ink-primary);
}

.modal-buttons {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-shrink: 0;
}

.btn-ghost {
  border: none;
  background: transparent;
  color: var(--ink-secondary);
  font: inherit;
  font-size: 0.8125rem;
  font-weight: 500;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  white-space: nowrap;
  cursor: pointer;
}

.btn-ghost:hover {
  background: var(--surface-subtle);
  color: var(--ink-primary);
}

.btn-primary {
  border: none;
  background: var(--brand);
  color: var(--brand-foreground);
  font: inherit;
  font-size: 0.8125rem;
  font-weight: 500;
  padding: var(--space-2) var(--space-4);
  border-radius: var(--radius-md);
  white-space: nowrap;
  cursor: pointer;
  transition: opacity 0.15s ease;
}

.btn-primary:hover:not(:disabled) {
  opacity: 0.9;
}

.btn-primary:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

/* Subtle focus without black ring on click */
button:focus,
input:focus,
textarea:focus {
  outline: none;
}

button:focus-visible {
  outline: 1.5px solid var(--border-control);
  outline-offset: 2px;
}

.task-text:focus-visible {
  outline: none;
}

@media (max-width: 640px) {
  .container {
    padding: var(--space-6) var(--space-4);
  }

  .row-action {
    opacity: 1;
  }

  .modal-card {
    padding: var(--space-4);
  }

  .modal-footer {
    flex-direction: column;
    align-items: stretch;
  }

  .modal-buttons {
    justify-content: flex-end;
  }
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    transition: none !important;
  }
}
</style>
