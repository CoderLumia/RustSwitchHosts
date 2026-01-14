export interface HostsScheme {
  id: string;
  name: string;
  description?: string;
  content: string;
  enabled: boolean;
  order: number;
  created_at: string;
  updated_at: string;
}

export interface AppData {
  version: string;
  schemes: HostsScheme[];
  active_scheme_ids: string[];
}
