"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
const electron_1 = require("electron");
const path = __importStar(require("path"));
const child_process_1 = require("child_process");
const util_1 = require("util");
const execFileAsync = (0, util_1.promisify)(child_process_1.execFile);
// Resolve the rcl binary — check cargo build output first, then PATH
function findRclBinary() {
    const cargoBin = path.resolve(__dirname, "..", "..", "..", "..", "target", "debug", "rcl");
    try {
        require("fs").accessSync(cargoBin, require("fs").constants.X_OK);
        return cargoBin;
    }
    catch {
        return "rcl"; // Fall back to PATH
    }
}
const RCL_BIN = findRclBinary();
async function runRcl(args) {
    try {
        const { stdout } = await execFileAsync(RCL_BIN, args, {
            timeout: 30000,
            maxBuffer: 10 * 1024 * 1024,
        });
        return stdout;
    }
    catch (err) {
        throw new Error(err.stderr || err.message || "rcl command failed");
    }
}
function createWindow() {
    const win = new electron_1.BrowserWindow({
        width: 1200,
        height: 780,
        minWidth: 800,
        minHeight: 500,
        titleBarStyle: "hiddenInset",
        backgroundColor: "#0a0a0c",
        webPreferences: {
            preload: path.join(__dirname, "preload.js"),
            contextIsolation: true,
            nodeIntegration: false,
        },
    });
    win.loadFile(path.join(__dirname, "..", "renderer", "index.html"));
    return win;
}
// --- IPC Handlers ---
electron_1.ipcMain.handle("rcl:ls", async (_event, prefix) => {
    const args = ["ls", "--json"];
    if (prefix)
        args.push(prefix);
    const out = await runRcl(args);
    return JSON.parse(out);
});
electron_1.ipcMain.handle("rcl:search", async (_event, query, level, limit) => {
    const out = await runRcl([
        "search",
        query,
        "--level",
        level,
        "--limit",
        String(limit),
        "--json",
    ]);
    return JSON.parse(out);
});
electron_1.ipcMain.handle("rcl:get", async (_event, docPath, level) => {
    // Search with exact path isn't available, so we use ls + filter
    // For now, search for the path content at the requested level
    const out = await runRcl(["search", docPath, "--level", level, "--limit", "1", "--json"]);
    const results = JSON.parse(out);
    return results[0] || null;
});
electron_1.ipcMain.handle("rcl:ingest", async (_event, source, prefix) => {
    const args = ["ingest", source];
    if (prefix)
        args.push("--prefix", prefix);
    return await runRcl(args);
});
electron_1.ipcMain.handle("rcl:rm", async (_event, docPath) => {
    return await runRcl(["rm", docPath]);
});
electron_1.ipcMain.handle("rcl:memories", async () => {
    const out = await runRcl(["memories", "--json"]);
    return JSON.parse(out);
});
electron_1.ipcMain.handle("rcl:remember", async (_event, key, value, source) => {
    const args = ["remember", key, value];
    if (source)
        args.push("--source", source);
    return await runRcl(args);
});
electron_1.ipcMain.handle("rcl:forget", async (_event, key) => {
    return await runRcl(["forget", key]);
});
electron_1.ipcMain.handle("dialog:openPath", async () => {
    const result = await electron_1.dialog.showOpenDialog({
        properties: ["openFile", "openDirectory"],
    });
    if (result.canceled || result.filePaths.length === 0)
        return null;
    return result.filePaths[0];
});
// --- App Lifecycle ---
electron_1.app.whenReady().then(() => {
    createWindow();
    electron_1.app.on("activate", () => {
        if (electron_1.BrowserWindow.getAllWindows().length === 0)
            createWindow();
    });
});
electron_1.app.on("window-all-closed", () => {
    if (process.platform !== "darwin")
        electron_1.app.quit();
});
//# sourceMappingURL=index.js.map