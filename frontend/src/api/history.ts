import { invoke } from '@tauri-apps/api/core';

export interface HistoryAction {
  type: 'scheme_enabled' | 'scheme_disabled';
  scheme_id?: string;
  scheme_name?: string;
}

export interface HostsHistory {
  id: string;
  action: HistoryAction;
  hosts_content: string;
  timestamp: string;
  user?: string;
}

export const historyApi = {
  // 获取历史记录列表
  async getList(limit?: number): Promise<HostsHistory[]> {
    try {
      return await invoke('get_hosts_history', { limit });
    } catch (error) {
      console.error('Failed to get history list:', error);
      throw error;
    }
  },

  // 获取历史记录详情
  async getDetail(id: string): Promise<HostsHistory> {
    try {
      return await invoke('get_history_detail', { id });
    } catch (error) {
      console.error('Failed to get history detail:', error);
      throw error;
    }
  },

  // 获取历史记录的 hosts 内容
  async getContent(id: string): Promise<string> {
    try {
      return await invoke('get_history_content', { id });
    } catch (error) {
      console.error('Failed to get history content:', error);
      throw error;
    }
  },
};
