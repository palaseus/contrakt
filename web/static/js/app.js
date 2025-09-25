// Contrakt IDE JavaScript Application

class ContraktIDE {
    constructor() {
        this.editor = null;
        this.currentLanguage = 'rust';
        this.currentContract = null;
        this.isNodeRunning = false;
        
        this.init();
    }
    
    init() {
        this.setupEventListeners();
        this.initializeEditor();
        this.loadDefaultCode();
        this.loadContracts();
        this.loadEvents();
    }
    
    setupEventListeners() {
        // Tab navigation
        document.querySelectorAll('.nav-btn').forEach(btn => {
            btn.addEventListener('click', (e) => {
                this.switchTab(e.target.dataset.tab);
            });
        });
        
        // Language selection
        document.getElementById('language').addEventListener('change', (e) => {
            this.currentLanguage = e.target.value;
            this.updateEditorMode();
        });
        
        // Compile button
        document.getElementById('compile-btn').addEventListener('click', () => {
            this.compileContract();
        });
        
        // Deploy button
        document.getElementById('deploy-btn').addEventListener('click', () => {
            this.deployContract();
        });
        
        // Save button
        document.getElementById('save-btn').addEventListener('click', () => {
            this.saveContract();
        });
        
        // New file button
        document.getElementById('new-file').addEventListener('click', () => {
            this.newFile();
        });
        
        // Load file button
        document.getElementById('load-file').addEventListener('click', () => {
            this.loadFile();
        });
        
        // Output tabs
        document.querySelectorAll('.output-tab').forEach(tab => {
            tab.addEventListener('click', (e) => {
                this.switchOutputTab(e.target.dataset.output);
            });
        });
        
        // Function call
        document.getElementById('call-function').addEventListener('click', () => {
            this.callFunction();
        });
        
        // Explorer refresh
        document.getElementById('refresh-explorer').addEventListener('click', () => {
            this.loadContracts();
            this.loadEvents();
        });
        
        // Network controls
        document.getElementById('start-node').addEventListener('click', () => {
            this.startNode();
        });
        
        document.getElementById('stop-node').addEventListener('click', () => {
            this.stopNode();
        });
    }
    
    initializeEditor() {
        const textarea = document.getElementById('code-editor');
        
        this.editor = CodeMirror.fromTextArea(textarea, {
            mode: 'rust',
            theme: 'monokai',
            lineNumbers: true,
            autoCloseBrackets: true,
            matchBrackets: true,
            indentUnit: 4,
            tabSize: 4,
            lineWrapping: true,
            foldGutter: true,
            gutters: ['CodeMirror-linenumbers', 'CodeMirror-foldgutter']
        });
        
        this.editor.setSize('100%', '100%');
    }
    
    updateEditorMode() {
        const modeMap = {
            'rust': 'rust',
            'go': 'go',
            'python': 'python',
            'cpp': 'clike'
        };
        
        this.editor.setOption('mode', modeMap[this.currentLanguage] || 'text');
    }
    
    switchTab(tabName) {
        // Update nav buttons
        document.querySelectorAll('.nav-btn').forEach(btn => {
            btn.classList.remove('active');
        });
        document.querySelector(`[data-tab="${tabName}"]`).classList.add('active');
        
        // Update tab content
        document.querySelectorAll('.tab-content').forEach(content => {
            content.classList.remove('active');
        });
        document.getElementById(tabName).classList.add('active');
        
        // Load data for the tab
        if (tabName === 'explorer') {
            this.loadContracts();
            this.loadEvents();
        } else if (tabName === 'network') {
            this.loadNetworkStatus();
        }
    }
    
    switchOutputTab(outputName) {
        // Update output tabs
        document.querySelectorAll('.output-tab').forEach(tab => {
            tab.classList.remove('active');
        });
        document.querySelector(`[data-output="${outputName}"]`).classList.add('active');
        
        // Update output panels
        document.querySelectorAll('.output-panel').forEach(panel => {
            panel.classList.remove('active');
        });
        document.getElementById(`${outputName}-output`).classList.add('active');
    }
    
    loadDefaultCode() {
        const defaultCode = {
            rust: `// Rust Smart Contract Example
use contrakt_sdk::*;

#[no_mangle]
pub extern "C" fn get_value() -> i32 {
    42
}

#[no_mangle]
pub extern "C" fn increment() -> i32 {
    let current = get_value();
    current + 1
}

#[no_mangle]
pub extern "C" fn decrement() -> i32 {
    let current = get_value();
    current - 1
}`,
            go: `// Go Smart Contract Example
package main

import "C"

//export get_value
func get_value() C.int {
    return 42
}

//export increment
func increment() C.int {
    return get_value() + 1
}

//export decrement
func decrement() C.int {
    return get_value() - 1
}

func main() {}`,
            python: `# Python Smart Contract Example (Coming Soon)
def get_value():
    return 42

def increment():
    return get_value() + 1

def decrement():
    return get_value() - 1`,
            cpp: `// C++ Smart Contract Example (Coming Soon)
#include <iostream>

extern "C" {
    int get_value() {
        return 42;
    }
    
    int increment() {
        return get_value() + 1;
    }
    
    int decrement() {
        return get_value() - 1;
    }
}`
        };
        
        this.editor.setValue(defaultCode[this.currentLanguage] || '');
    }
    
    async compileContract() {
        const source = this.editor.getValue();
        const language = this.currentLanguage;
        
        this.showCompilationLog('Compiling contract...');
        
        try {
            const response = await fetch('/api/compile', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    language: language,
                    source: source
                })
            });
            
            const result = await response.json();
            
            if (result.success) {
                this.showCompilationLog(`Compilation successful!\n\nFunctions: ${result.metadata.functions.join(', ')}\nSize: ${result.wasm_size} bytes\nTime: ${result.metadata.compilation_time_ms}ms`);
                document.getElementById('deploy-btn').disabled = false;
                this.switchOutputTab('deployment');
            } else {
                this.showCompilationLog(`Compilation failed:\n${result.error}`);
            }
        } catch (error) {
            this.showCompilationLog(`Error: ${error.message}`);
        }
    }
    
    async deployContract() {
        const source = this.editor.getValue();
        const language = this.currentLanguage;
        const address = document.getElementById('contract-address').value || `0x${Math.random().toString(16).substr(2, 40)}`;
        
        this.showDeploymentStatus('Deploying contract...');
        
        try {
            const response = await fetch('/api/contracts', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    language: language,
                    source: source,
                    address: address
                })
            });
            
            const result = await response.json();
            
            if (result.success) {
                this.showDeploymentStatus(`Contract deployed successfully!\nContract ID: ${result.contract_id}`);
                this.currentContract = result.contract_id;
                this.loadFunctionList(result.compilation.functions);
                this.switchOutputTab('interaction');
            } else {
                this.showDeploymentStatus(`Deployment failed: ${result.error}`);
            }
        } catch (error) {
            this.showDeploymentStatus(`Error: ${error.message}`);
        }
    }
    
    async callFunction() {
        if (!this.currentContract) {
            this.showFunctionResult('No contract deployed. Please deploy a contract first.');
            return;
        }
        
        const functionName = document.getElementById('function-name').value;
        const argsText = document.getElementById('function-args').value;
        
        if (!functionName) {
            this.showFunctionResult('Please select a function to call.');
            return;
        }
        
        let args = {};
        if (argsText.trim()) {
            try {
                args = JSON.parse(argsText);
            } catch (e) {
                this.showFunctionResult(`Invalid JSON arguments: ${e.message}`);
                return;
            }
        }
        
        this.showFunctionResult('Calling function...');
        
        try {
            const response = await fetch(`/api/contracts/${this.currentContract}/call`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    function: functionName,
                    args: args
                })
            });
            
            const result = await response.json();
            
            if (result.success) {
                this.showFunctionResult(`Function call successful!\nResult: ${JSON.stringify(result.result, null, 2)}`);
            } else {
                this.showFunctionResult(`Function call failed: ${result.error}`);
            }
        } catch (error) {
            this.showFunctionResult(`Error: ${error.message}`);
        }
    }
    
    async loadContracts() {
        try {
            const response = await fetch('/api/contracts');
            const contracts = await response.json();
            
            const contractsList = document.getElementById('contracts-list');
            contractsList.innerHTML = '';
            
            contracts.forEach(contract => {
                const contractCard = document.createElement('div');
                contractCard.className = 'contract-card';
                contractCard.innerHTML = `
                    <h4>${contract.id}</h4>
                    <p><strong>Address:</strong> ${contract.address}</p>
                    <p><strong>Language:</strong> ${contract.language}</p>
                    <p><strong>Functions:</strong> ${contract.functions.join(', ')}</p>
                    <p><strong>Deployed:</strong> ${contract.deployed_at}</p>
                `;
                contractsList.appendChild(contractCard);
            });
            
            document.getElementById('total-contracts').textContent = contracts.length;
        } catch (error) {
            console.error('Error loading contracts:', error);
        }
    }
    
    async loadEvents() {
        try {
            const response = await fetch('/api/events');
            const events = await response.json();
            
            const eventsList = document.getElementById('events-list');
            eventsList.innerHTML = '';
            
            events.forEach(event => {
                const eventItem = document.createElement('div');
                eventItem.className = 'event-item';
                eventItem.innerHTML = `
                    <h4>${event.event_type}</h4>
                    <p><strong>Contract:</strong> ${event.contract_id}</p>
                    <p><strong>Data:</strong> ${JSON.stringify(event.data)}</p>
                    <p><strong>Block:</strong> ${event.block_number}</p>
                `;
                eventsList.appendChild(eventItem);
            });
            
            document.getElementById('total-events').textContent = events.length;
        } catch (error) {
            console.error('Error loading events:', error);
        }
    }
    
    loadFunctionList(functions) {
        const functionSelect = document.getElementById('function-name');
        functionSelect.innerHTML = '<option value="">Select function...</option>';
        
        functions.forEach(func => {
            const option = document.createElement('option');
            option.value = func;
            option.textContent = func;
            functionSelect.appendChild(option);
        });
    }
    
    showCompilationLog(message) {
        document.getElementById('compilation-log').textContent = message;
    }
    
    showDeploymentStatus(message) {
        document.getElementById('deployment-status').textContent = message;
    }
    
    showFunctionResult(message) {
        document.getElementById('function-result').textContent = message;
    }
    
    saveContract() {
        const source = this.editor.getValue();
        const blob = new Blob([source], { type: 'text/plain' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `contract.${this.currentLanguage}`;
        a.click();
        URL.revokeObjectURL(url);
    }
    
    newFile() {
        this.editor.setValue('');
        this.currentContract = null;
        document.getElementById('deploy-btn').disabled = true;
        this.switchOutputTab('compilation');
    }
    
    loadFile() {
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = '.rs,.go,.py,.cpp';
        input.onchange = (e) => {
            const file = e.target.files[0];
            if (file) {
                const reader = new FileReader();
                reader.onload = (e) => {
                    this.editor.setValue(e.target.result);
                };
                reader.readAsText(file);
            }
        };
        input.click();
    }
    
    async startNode() {
        const nodeId = document.getElementById('node-id').value || `node_${Math.random().toString(16).substr(2, 8)}`;
        const listenAddress = document.getElementById('listen-address').value;
        const bootstrapPeers = document.getElementById('bootstrap-peers').value.split('\n').filter(p => p.trim());
        const validatorMode = document.getElementById('validator-mode').checked;
        const blockTime = parseInt(document.getElementById('block-time').value);
        
        this.showNetworkStatus('Starting node...');
        
        // In a real implementation, this would start the actual node
        setTimeout(() => {
            this.isNodeRunning = true;
            this.showNetworkStatus('Node started successfully!');
            this.loadNetworkStatus();
        }, 2000);
    }
    
    stopNode() {
        this.isNodeRunning = false;
        this.showNetworkStatus('Node stopped');
        this.loadNetworkStatus();
    }
    
    loadNetworkStatus() {
        document.getElementById('node-status').textContent = this.isNodeRunning ? 'Running' : 'Stopped';
        document.getElementById('connected-peers').textContent = this.isNodeRunning ? Math.floor(Math.random() * 10) : '0';
        document.getElementById('consensus-status').textContent = this.isNodeRunning ? 'Active' : 'Inactive';
        document.getElementById('network-status').textContent = this.isNodeRunning ? 'Connected' : 'Disconnected';
    }
}

// Initialize the application when the page loads
document.addEventListener('DOMContentLoaded', () => {
    new ContraktIDE();
});
