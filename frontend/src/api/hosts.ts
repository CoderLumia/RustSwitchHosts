import { invoke } from '@tauri-apps/api/core';

export const hostsApi = {
  async read(): Promise<string> {
    try {
      return await invoke('read_hosts_file_cmd');
    } catch (error) {
      console.error('Failed to read hosts file:', error);
      throw error;
    }
  },

  async write(content: string): Promise<void> {
    try {
      return await invoke('write_hosts_file_cmd', { content });
    } catch (error) {
      console.error('Failed to write hosts file:', error);
      throw error;
    }
  },

  async apply(): Promise<void> {
    try {
      return await invoke('apply_schemes');
    } catch (error) {
      console.error('Failed to apply schemes:', error);
      throw error;
    }
  },

  async checkPermission(): Promise<boolean> {
    try {
      return await invoke('check_permission_cmd');
    } catch (error) {
      console.error('Failed to check permission:', error);
      // 如果不在 Tauri 环境中或调用失败，返回 false
      return false;
    }
  },
};
