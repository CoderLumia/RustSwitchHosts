import { create } from 'zustand';
import { schemesApi } from '../api/schemes';
import type { HostsScheme } from '../types/scheme';

interface SchemesState {
  schemes: HostsScheme[];
  loading: boolean;
  error: string | null;

  fetchSchemes: () => Promise<void>;
  createScheme: (name: string, content: string, description?: string) => Promise<HostsScheme>;
  updateScheme: (id: string, updates: { name?: string; content?: string; description?: string }) => Promise<void>;
  deleteScheme: (id: string) => Promise<void>;
  toggleScheme: (id: string, enabled: boolean) => Promise<void>;
}

export const useSchemesStore = create<SchemesState>((set) => ({
  schemes: [],
  loading: false,
  error: null,

  fetchSchemes: async () => {
    set({ loading: true, error: null });
    try {
      const schemes = await schemesApi.getAll();
      set({ schemes, loading: false });
    } catch (error) {
      set({ error: String(error), loading: false });
    }
  },

  createScheme: async (name, content, description) => {
    try {
      const newScheme = await schemesApi.create(name, content, description);
      set((state) => ({
        schemes: [...state.schemes, newScheme],
      }));
      return newScheme;
    } catch (error) {
      set({ error: String(error) });
      throw error;
    }
  },

  updateScheme: async (id, updates) => {
    try {
      const updated = await schemesApi.update(id, updates);
      set((state) => ({
        schemes: state.schemes.map((s) => (s.id === id ? updated : s)),
      }));
    } catch (error) {
      set({ error: String(error) });
    }
  },

  deleteScheme: async (id) => {
    try {
      await schemesApi.delete(id);
      set((state) => ({
        schemes: state.schemes.filter((s) => s.id !== id),
      }));
    } catch (error) {
      set({ error: String(error) });
    }
  },

  toggleScheme: async (id, enabled) => {
    try {
      await schemesApi.toggle(id, enabled);
      set((state) => ({
        schemes: state.schemes.map((s) =>
          s.id === id ? { ...s, enabled } : s
        ),
      }));
    } catch (error) {
      set({ error: String(error) });
    }
  },
}));
