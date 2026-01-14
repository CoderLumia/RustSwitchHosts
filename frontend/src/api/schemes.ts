import { invoke } from '@tauri-apps/api/core';
import type { HostsScheme } from '../types/scheme';

export const schemesApi = {
  async getAll(): Promise<HostsScheme[]> {
    try {
      return await invoke('get_schemes');
    } catch (error) {
      console.error('Failed to get schemes:', error);
      throw error;
    }
  },

  async getById(id: string): Promise<HostsScheme> {
    try {
      return await invoke('get_scheme', { id });
    } catch (error) {
      console.error('Failed to get scheme:', error);
      throw error;
    }
  },

  async create(
    name: string,
    content: string,
    description?: string
  ): Promise<HostsScheme> {
    try {
      return await invoke('create_scheme', { name, content, description });
    } catch (error) {
      console.error('Failed to create scheme:', error);
      throw error;
    }
  },

  async update(
    id: string,
    updates: {
      name?: string;
      content?: string;
      description?: string;
    }
  ): Promise<HostsScheme> {
    try {
      return await invoke('update_scheme', { id, ...updates });
    } catch (error) {
      console.error('Failed to update scheme:', error);
      throw error;
    }
  },

  async delete(id: string): Promise<void> {
    try {
      return await invoke('delete_scheme', { id });
    } catch (error) {
      console.error('Failed to delete scheme:', error);
      throw error;
    }
  },

  async toggle(id: string, enabled: boolean): Promise<void> {
    try {
      return await invoke('toggle_scheme', { id, enabled });
    } catch (error) {
      console.error('Failed to toggle scheme:', error);
      throw error;
    }
  },
};
