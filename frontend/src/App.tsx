import { useState, useEffect } from 'react';
import { Sidebar } from './components/Sidebar';
import { HostsContentViewer } from './components/HostsContentViewer';
import { HistoryList } from './components/HistoryList';
import { useSchemesStore } from './store/schemesStore';

function App() {
  const { schemes, fetchSchemes } = useSchemesStore();
  const [selectedId, setSelectedId] = useState<string | null>(null); // null 表示选中"系统 Hosts"
  const [activeTab, setActiveTab] = useState<'hosts' | 'history'>('hosts');

  const selectedScheme = selectedId ? schemes.find(s => s.id === selectedId) || null : null;

  const handleToggle = (_id: string, _enabled: boolean) => {
    // 切换操作由 HostsContentViewer 监听 schemes 变化自动处理
    // 这里不需要手动刷新，因为 HostsContentViewer 会监听方案状态变化
  };

  useEffect(() => {
    fetchSchemes();
  }, []);

  return (
    <div className="h-screen flex flex-col bg-white overflow-hidden">
      {/* 主布局 */}
      <div className="flex flex-1 overflow-hidden">
        {/* 左侧边栏 */}
        <Sidebar
          selectedId={selectedId}
          onSelect={setSelectedId}
          onToggle={handleToggle}
        />

        {/* 右侧内容区 */}
        <div className="flex-1 flex flex-col">
          {/* 标签页切换 */}
          <div className="border-b flex">
            <button
              onClick={() => setActiveTab('hosts')}
              className={`px-4 py-2 text-sm font-medium ${
                activeTab === 'hosts'
                  ? 'text-blue-600 border-b-2 border-blue-600'
                  : 'text-gray-500 hover:text-gray-700'
              }`}
            >
              Hosts 内容
            </button>
            <button
              onClick={() => setActiveTab('history')}
              className={`px-4 py-2 text-sm font-medium ${
                activeTab === 'history'
                  ? 'text-blue-600 border-b-2 border-blue-600'
                  : 'text-gray-500 hover:text-gray-700'
              }`}
            >
              变更历史
            </button>
          </div>

          {/* 内容区域 */}
          {activeTab === 'hosts' ? (
            <HostsContentViewer
              selectedId={selectedId}
              selectedScheme={selectedScheme}
            />
          ) : (
            <HistoryList />
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
