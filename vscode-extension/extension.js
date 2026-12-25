const { spawn } = require('node:child_process');
const { existsSync } = require('node:fs');
const { homedir } = require('node:os');
const path = require('node:path');
const vscode = require('vscode');

let pending;
let lastReport;

exports.activate = (context) => {
    context.subscriptions.push(
        vscode.window.onDidChangeActiveTextEditor(schedule),
        vscode.window.onDidChangeWindowState(schedule),
        vscode.workspace.onDidOpenTextDocument(schedule),
        vscode.workspace.onDidChangeWorkspaceFolders(schedule),
        { dispose: () => clearTimeout(pending) },
    );
    schedule();
};

function schedule() {
    clearTimeout(pending);
    pending = setTimeout(report, 200);
}

function report() {
    // Another window may have reported since, so a returning window always reports again...
    if (!vscode.window.state.focused) {
        lastReport = undefined;
        return;
    }

    const document = vscode.window.activeTextEditor?.document;
    const isFile = document && ['file', 'untitled', 'vscode-remote'].includes(document.uri.scheme);
    const folder =
        (isFile && vscode.workspace.getWorkspaceFolder(document.uri)) || vscode.workspace.workspaceFolders?.[0];
    const message = JSON.stringify({
        editor: vscode.env.uriScheme,
        project: folder?.uri.fsPath ?? null,
        language: isFile ? document.languageId : null,
    });

    if (message === lastReport) return;
    lastReport = message;

    const agent = spawn(agentPath(), ['editor'], { stdio: ['pipe', 'ignore', 'ignore'], windowsHide: true });
    agent.on('error', () => {});
    agent.stdin.on('error', () => {});
    agent.stdin.end(message);
}

function agentPath() {
    const installed = path.join(homedir(), '.cargo', 'bin', process.platform === 'win32' ? 'kairos.exe' : 'kairos');

    return existsSync(installed) ? installed : 'kairos';
}
