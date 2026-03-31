import { contextBridge, ipcRenderer } from "electron";

contextBridge.exposeInMainWorld("rcl", {
  ls: (prefix?: string) => ipcRenderer.invoke("rcl:ls", prefix),
  search: (query: string, level: string = "l0", limit: number = 10) =>
    ipcRenderer.invoke("rcl:search", query, level, limit),
  get: (path: string, level: string = "l0") =>
    ipcRenderer.invoke("rcl:get", path, level),
  ingest: (source: string, prefix?: string) =>
    ipcRenderer.invoke("rcl:ingest", source, prefix),
  rm: (path: string) => ipcRenderer.invoke("rcl:rm", path),
  memories: () => ipcRenderer.invoke("rcl:memories"),
  remember: (key: string, value: string, source?: string) =>
    ipcRenderer.invoke("rcl:remember", key, value, source),
  forget: (key: string) => ipcRenderer.invoke("rcl:forget", key),
  openPathDialog: () => ipcRenderer.invoke("dialog:openPath"),
});
