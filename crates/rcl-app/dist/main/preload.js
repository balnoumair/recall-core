"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const electron_1 = require("electron");
electron_1.contextBridge.exposeInMainWorld("rcl", {
    ls: (prefix) => electron_1.ipcRenderer.invoke("rcl:ls", prefix),
    search: (query, level = "l0", limit = 10) => electron_1.ipcRenderer.invoke("rcl:search", query, level, limit),
    get: (path, level = "l0") => electron_1.ipcRenderer.invoke("rcl:get", path, level),
    ingest: (source, prefix) => electron_1.ipcRenderer.invoke("rcl:ingest", source, prefix),
    rm: (path) => electron_1.ipcRenderer.invoke("rcl:rm", path),
    memories: () => electron_1.ipcRenderer.invoke("rcl:memories"),
    remember: (key, value, source) => electron_1.ipcRenderer.invoke("rcl:remember", key, value, source),
    forget: (key) => electron_1.ipcRenderer.invoke("rcl:forget", key),
    openPathDialog: () => electron_1.ipcRenderer.invoke("dialog:openPath"),
});
//# sourceMappingURL=preload.js.map