export type TaskWeight = 'low' | 'medium' | 'high';

export interface DeviceProfile {
  id: string;
  name: string;
}

export interface TeamMember {
  id: string;
  name: string;
  joinedAt: string;
}

export interface TeamFolder {
  id: string;
  name: string;
  isPersonal: boolean;
  createdAt: string;
}

export interface Task {
  id: string;
  folderId: string;
  title: string;
  description: string;
  completed: boolean;
  weight?: TaskWeight;
  dueDate?: string;
  assigneeId?: string;
  assigneeName?: string;
  createdAt: string;
  updatedAt?: string;
}

export type CommandErrorType = 'NotFound' | 'ValidationError' | 'StorageError' | 'Unknown';

export interface CommandError {
  type: CommandErrorType;
  message: string;
}

export interface AppInfo {
  os: string;
  version?: string;
}
