interface RclBridge {
  ls(prefix?: string): Promise<any[]>;
  search(query: string, level?: string, limit?: number): Promise<any[]>;
  get(path: string, level?: string): Promise<any>;
  ingest(source: string, prefix?: string): Promise<string>;
  rm(path: string): Promise<string>;
  memories(): Promise<any[]>;
  remember(key: string, value: string, source?: string): Promise<string>;
  forget(key: string): Promise<string>;
  openPathDialog(): Promise<string | null>;
}

interface Window {
  rcl: RclBridge;
}
