import { useState, useEffect } from 'react';
import Editor, { useMonaco } from '@monaco-editor/react';
import Split from 'react-split';
import { examples } from './examples';
import { tutorialSteps } from './tutorial';
import FullTutorial from './FullTutorial';

function App() {
  const [view, setView] = useState<'examples' | 'tutorial' | 'html-tutorial'>('tutorial');
  const [tutStep, setTutStep] = useState<number>(0);
  const [code, setCode] = useState<string>(tutorialSteps[0].code);
  const [output, setOutput] = useState<string>("");
  const [downloads, setDownloads] = useState<string[]>([]);
  const monaco = useMonaco();

  useEffect(() => {
    if (monaco) {
      monaco.languages.register({ id: 'clojureq' });
      monaco.languages.setMonarchTokensProvider('clojureq', {
        tokenizer: {
          root: [
            [/[a-zA-Z_0-9\-+*/=?<>]+/, 'identifier'],
            [/".*?"/, 'string'],
            [/:[a-zA-Z_0-9\-]+/, 'keyword'],
            [/\d+(\.\d+)?/, 'number'],
            [/[()\[\]{}]/, 'delimiter'],
            [/;;.*/, 'comment'],
          ]
        }
      });
      monaco.languages.registerCompletionItemProvider('clojureq', {
        provideCompletionItems: (model, position) => {
          const word = model.getWordUntilPosition(position);
          const range = {
            startLineNumber: position.lineNumber,
            endLineNumber: position.lineNumber,
            startColumn: word.startColumn,
            endColumn: word.endColumn,
          };
          const suggestions = [
            { label: 'qalloc', kind: monaco.languages.CompletionItemKind.Function, insertText: 'qalloc', range },
            { label: 'h', kind: monaco.languages.CompletionItemKind.Function, insertText: 'h', range },
            { label: 'x', kind: monaco.languages.CompletionItemKind.Function, insertText: 'x', range },
            { label: 'y', kind: monaco.languages.CompletionItemKind.Function, insertText: 'y', range },
            { label: 'z', kind: monaco.languages.CompletionItemKind.Function, insertText: 'z', range },
            { label: 't', kind: monaco.languages.CompletionItemKind.Function, insertText: 't', range },
            { label: 's', kind: monaco.languages.CompletionItemKind.Function, insertText: 's', range },
            { label: 'rx', kind: monaco.languages.CompletionItemKind.Function, insertText: 'rx', range },
            { label: 'ry', kind: monaco.languages.CompletionItemKind.Function, insertText: 'ry', range },
            { label: 'rz', kind: monaco.languages.CompletionItemKind.Function, insertText: 'rz', range },
            { label: 'p', kind: monaco.languages.CompletionItemKind.Function, insertText: 'p', range },
            { label: 'cx', kind: monaco.languages.CompletionItemKind.Function, insertText: 'cx', range },
            { label: 'cz', kind: monaco.languages.CompletionItemKind.Function, insertText: 'cz', range },
            { label: 'swap', kind: monaco.languages.CompletionItemKind.Function, insertText: 'swap', range },
            { label: 'ccx', kind: monaco.languages.CompletionItemKind.Function, insertText: 'ccx', range },
            { label: 'measure', kind: monaco.languages.CompletionItemKind.Function, insertText: 'measure', range },
            { label: 'seq-q', kind: monaco.languages.CompletionItemKind.Function, insertText: 'seq-q', range },
            { label: 'compile-qasm', kind: monaco.languages.CompletionItemKind.Function, insertText: 'compile-qasm', range },
            { label: 'save-qasm', kind: monaco.languages.CompletionItemKind.Function, insertText: 'save-qasm', range },
            { label: 'simulate', kind: monaco.languages.CompletionItemKind.Function, insertText: 'simulate', range },
            { label: 'dotimes-q', kind: monaco.languages.CompletionItemKind.Keyword, insertText: 'dotimes-q', range },
            { label: 'def', kind: monaco.languages.CompletionItemKind.Keyword, insertText: 'def', range },
            { label: 'if', kind: monaco.languages.CompletionItemKind.Keyword, insertText: 'if', range },
            { label: 'when', kind: monaco.languages.CompletionItemKind.Keyword, insertText: 'when', range },
          ];
          return { suggestions };
        }
      });
    }
  }, [monaco]);

  const handleRun = async () => {
    setOutput("Compiling...");
    setDownloads([]);
    try {
      const response = await fetch('/api/eval', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code })
      });
      const data = await response.json();
      if (data.error) {
        setOutput(`Error:\n${data.error}`);
      } else {
        setOutput(`Output:\n${data.result}`);
        if (data.downloads) {
          setDownloads(data.downloads);
        }
      }
    } catch (err: any) {
      setOutput(`Request failed: ${err.message}`);
    }
  };

  const loadExample = (exCode: string) => {
    setCode(exCode);
    setOutput("");
    setDownloads([]);
  };

  const nextStep = () => {
    if (tutStep < tutorialSteps.length - 1) {
      setTutStep(tutStep + 1);
      setCode(tutorialSteps[tutStep + 1].code);
      setOutput("");
      setDownloads([]);
    }
  };

  const prevStep = () => {
    if (tutStep > 0) {
      setTutStep(tutStep - 1);
      setCode(tutorialSteps[tutStep - 1].code);
      setOutput("");
      setDownloads([]);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', fontFamily: 'sans-serif' }}>
      <header style={{ backgroundColor: '#282c34', color: 'white', padding: '1rem', display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '1rem' }}>
          <img src="/favicon.svg" alt="ClojureQ Logo" style={{ height: '32px', width: '32px' }} />
          <h1 style={{ margin: 0, fontSize: '1.5rem' }}>ClojureQ Web IDE</h1>
          <select 
            value={view} 
            onChange={(e) => {
              const newView = e.target.value as 'examples' | 'tutorial' | 'html-tutorial';
              setView(newView);
              if (newView === 'tutorial') setCode(tutorialSteps[tutStep].code);
              else if (newView === 'examples') setCode(examples[0].code);
              setOutput("");
            }}
            style={{ padding: '0.5rem', borderRadius: '4px' }}
          >
            <option value="tutorial">Interactive Tutorial</option>
            <option value="examples">Examples Library</option>
            <option value="html-tutorial">Full Documentation</option>
          </select>
        </div>
        {view !== 'html-tutorial' && (
          <button 
            onClick={handleRun}
            style={{ padding: '0.5rem 1rem', fontSize: '1rem', backgroundColor: '#61dafb', border: 'none', borderRadius: '4px', cursor: 'pointer', fontWeight: 'bold' }}
          >
            Run Code
          </button>
        )}
      </header>
      {view === 'html-tutorial' ? (
        <FullTutorial />
      ) : (
        <Split 
          sizes={[20, 50, 30]} 
          minSize={[200, 300, 200]} 
          gutterSize={10} 
          style={{ display: 'flex', flex: 1, width: '100%', overflow: 'hidden' }}
        >
        {/* Left Sidebar or Tutorial Pane */}
        <div style={{ backgroundColor: '#f0f0f0', padding: '1rem', overflowY: 'auto', display: 'flex', flexDirection: 'column', height: '100%' }}>
          {view === 'examples' ? (
            <>
              <h2 style={{ marginTop: 0, fontSize: '1.2rem', color: '#333' }}>Examples</h2>
              <ul style={{ listStyleType: 'none', padding: 0 }}>
                {examples.map((ex) => (
                  <li key={ex.id} style={{ marginBottom: '0.5rem' }}>
                    <button 
                      onClick={() => loadExample(ex.code)}
                      style={{ width: '100%', textAlign: 'left', padding: '0.5rem', border: '1px solid #ccc', borderRadius: '4px', backgroundColor: 'white', color: '#333', cursor: 'pointer' }}
                    >
                      {ex.title}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', flex: '1 0 auto' }}>
              <h2 style={{ marginTop: 0, fontSize: '1.2rem', color: '#333' }}>Step {tutStep + 1}: {tutorialSteps[tutStep].title}</h2>
              <div style={{ whiteSpace: 'pre-wrap', lineHeight: '1.5', color: '#444', marginBottom: '1rem' }}>
                {tutorialSteps[tutStep].content}
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: 'auto', paddingBottom: '1rem' }}>
                <button onClick={prevStep} disabled={tutStep === 0} style={{ padding: '0.5rem', cursor: tutStep === 0 ? 'not-allowed' : 'pointer', color: '#333' }}>Back</button>
                <button onClick={nextStep} disabled={tutStep === tutorialSteps.length - 1} style={{ padding: '0.5rem', cursor: tutStep === tutorialSteps.length - 1 ? 'not-allowed' : 'pointer', color: '#333' }}>Next</button>
              </div>
            </div>
          )}
        </div>

        {/* Editor Pane */}
        <div style={{ display: 'flex', flexDirection: 'column', height: '100%' }}>
          <Editor
            height="100%"
            language="clojureq"
            theme="vs-dark"
            value={code}
            onChange={(val) => setCode(val || "")}
            options={{ minimap: { enabled: false }, fontSize: 14 }}
          />
        </div>

        {/* Output Console */}
        <div style={{ backgroundColor: '#1e1e1e', color: '#d4d4d4', padding: '1rem', overflowY: 'auto', height: '100%' }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
            <h3 style={{ marginTop: 0, color: '#61dafb' }}>Console Output</h3>
            {downloads.length > 0 && (
              <div style={{ display: 'flex', gap: '0.5rem' }}>
                {downloads.map((url, idx) => {
                  const filename = url.split('/').pop();
                  return (
                    <a 
                      key={idx}
                      href={url}
                      download={filename}
                      style={{ padding: '0.4rem 0.8rem', fontSize: '0.9rem', backgroundColor: '#4caf50', color: '#fff', border: 'none', borderRadius: '4px', cursor: 'pointer', fontWeight: 'bold', textDecoration: 'none' }}
                    >
                      Download {filename}
                    </a>
                  );
                })}
              </div>
            )}
          </div>
          <pre style={{ whiteSpace: 'pre-wrap', wordWrap: 'break-word', fontFamily: 'monospace' }}>{output}</pre>
        </div>
      </Split>
      )}
    </div>
  );
}

export default App;
