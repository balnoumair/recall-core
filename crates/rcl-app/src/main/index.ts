import { app, BrowserWindow, ipcMain, dialog } from "electron";
import * as path from "path";
import { execFile } from "child_process";
import { promisify } from "util";

const execFileAsync = promisify(execFile);

// Resolve the rcl binary — check cargo build output first, then PATH
function findRclBinary(): string {
  const cargoBin = path.resolve(
    __dirname,
    "..",
    "..",
    "..",
    "..",
    "target",
    "debug",
    "rcl"
  );
  try {
    require("fs").accessSync(cargoBin, require("fs").constants.X_OK);
    return cargoBin;
  } catch {
    return "rcl"; // Fall back to PATH
  }
}

const RCL_BIN = findRclBinary();

async function runRcl(args: string[]): Promise<string> {
  try {
    const { stdout } = await execFileAsync(RCL_BIN, args, {
      timeout: 30000,
      maxBuffer: 10 * 1024 * 1024,
    });
    return stdout;
  } catch (err: any) {
    throw new Error(err.stderr || err.message || "rcl command failed");
  }
}

function createWindow(): BrowserWindow {
  const win = new BrowserWindow({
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

ipcMain.handle("rcl:ls", async (_event, prefix?: string) => {
  const args = ["ls", "--json"];
  if (prefix) args.push(prefix);
  const out = await runRcl(args);
  return JSON.parse(out);
});

ipcMain.handle(
  "rcl:search",
  async (_event, query: string, level: string, limit: number) => {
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
  }
);

ipcMain.handle("rcl:get", async (_event, docPath: string, level: string) => {
  // Search with exact path isn't available, so we use ls + filter
  // For now, search for the path content at the requested level
  const out = await runRcl(["search", docPath, "--level", level, "--limit", "1", "--json"]);
  const results = JSON.parse(out);
  return results[0] || null;
});

ipcMain.handle("rcl:ingest", async (_event, source: string, prefix?: string) => {
  const args = ["ingest", source];
  if (prefix) args.push("--prefix", prefix);
  return await runRcl(args);
});

ipcMain.handle("rcl:rm", async (_event, docPath: string) => {
  return await runRcl(["rm", docPath]);
});

ipcMain.handle("rcl:memories", async () => {
  const out = await runRcl(["memories", "--json"]);
  return JSON.parse(out);
});

ipcMain.handle(
  "rcl:remember",
  async (_event, key: string, value: string, source?: string) => {
    const args = ["remember", key, value];
    if (source) args.push("--source", source);
    return await runRcl(args);
  }
);

ipcMain.handle("rcl:forget", async (_event, key: string) => {
  return await runRcl(["forget", key]);
});

ipcMain.handle("dialog:openPath", async () => {
  const result = await dialog.showOpenDialog({
    properties: ["openFile", "openDirectory"],
  });
  if (result.canceled || result.filePaths.length === 0) return null;
  return result.filePaths[0];
});

// --- App Lifecycle ---

app.whenReady().then(() => {
  createWindow();

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") app.quit();
});
