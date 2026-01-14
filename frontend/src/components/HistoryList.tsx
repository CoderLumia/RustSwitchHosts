import React, { useState, useEffect } from 'react';
import { historyApi, HostsHistory } from '../api/history';

export const HistoryList: React.FC = () => {
  const [histories, setHistories] = useState<HostsHistory[]>([]);
  const [loading, setLoading] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadHistories();
  }, []);

  const loadHistories = async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await historyApi.getList(50);
      setHistories(data || []);
    } catch (error) {
      console.error('Failed to load histories:', error);
      const errorMsg = error instanceof Error ? error.message : String(error);
      // 如果是文件不存在，不显示错误，只显示空列表
      if (!errorMsg.includes('not found') && !errorMsg.includes('No such file')) {
        setError('加载历史记录失败：' + errorMsg);
      }
      setHistories([]);
    } finally {
      setLoading(false);
    }
  };

  const formatTime = (timestamp: string) => {
    return new Date(timestamp).toLocaleString('zh-CN');
  };

  const getActionText = (action: HostsHistory['action']) => {
    if (action.type === 'scheme_enabled') {
      return `启用方案: ${action.scheme_name || ''}`;
    } else {
      return `停用方案: ${action.scheme_name || ''}`;
    }
  };

  if (loading) {
    return <div className="p-4 text-gray-500">加载中...</div>;
  }

  return (
    <div className="flex flex-col h-full">
      <div className="p-4 border-b">
        <h2 className="text-lg font-semibold">变更历史</h2>
      </div>
      <div className="flex-1 overflow-y-auto">
        {error && (
          <div className="p-4 bg-red-50 border border-red-200 rounded m-4">
            <p className="text-sm text-red-700">{error}</p>
          </div>
        )}
        {!error && histories.length === 0 ? (
          <div className="p-4 text-gray-500 text-center">暂无历史记录</div>
        ) : !error ? (
          <div className="divide-y">
            {histories.map(history => (
              <div
                key={history.id}
                className={`p-4 cursor-pointer hover:bg-gray-50 ${
                  selectedId === history.id ? 'bg-blue-50' : ''
                }`}
                onClick={() => setSelectedId(history.id)}
              >
                <div className="font-medium text-gray-900">
                  {getActionText(history.action)}
                </div>
                <div className="text-sm text-gray-500 mt-1">
                  {formatTime(history.timestamp)}
                </div>
              </div>
            ))}
          </div>
        ) : null}
      </div>
      {selectedId && (
        <HistoryDetail id={selectedId} onClose={() => setSelectedId(null)} />
      )}
    </div>
  );
};

const HistoryDetail: React.FC<{ id: string; onClose: () => void }> = ({ id, onClose }) => {
  const [history, setHistory] = useState<HostsHistory | null>(null);
  const [loading, setLoading] = useState(false);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    loadDetail();
  }, [id]);

  const loadDetail = async () => {
    setLoading(true);
    try {
      const data = await historyApi.getDetail(id);
      setHistory(data);
    } catch (error) {
      console.error('Failed to load history detail:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleCopy = async () => {
    if (!history) return;

    try {
      await navigator.clipboard.writeText(history.hosts_content);
      setCopied(true);
      setTimeout(() => {
        setCopied(false);
      }, 2000);
    } catch (error) {
      console.error('Failed to copy to clipboard:', error);
      alert('复制失败，请手动选择文本复制');
    }
  };

  if (loading) {
    return (
      <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
        <div className="bg-white rounded-lg p-6">
          <div className="text-gray-500">加载中...</div>
        </div>
      </div>
    );
  }

  if (!history) {
    return null;
  }

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
      <div className="bg-white rounded-lg w-4/5 h-4/5 flex flex-col">
        <div className="p-4 border-b flex justify-between items-center">
          <h3 className="text-lg font-semibold">历史详情</h3>
          <button
            onClick={onClose}
            className="px-4 py-2 text-sm border border-gray-300 rounded hover:bg-gray-50"
          >
            关闭
          </button>
        </div>
        <div className="flex-1 overflow-auto p-4">
          <div className="mb-4">
            <div className="text-sm text-gray-600 mb-2">
              <strong>操作类型：</strong>
              {history.action.type === 'scheme_enabled' ? '启用方案' : '停用方案'}
            </div>
            {history.action.scheme_name && (
              <div className="text-sm text-gray-600 mb-2">
                <strong>方案名称：</strong>
                {history.action.scheme_name}
              </div>
            )}
            <div className="text-sm text-gray-600 mb-2">
              <strong>时间：</strong>
              {new Date(history.timestamp).toLocaleString('zh-CN')}
            </div>
          </div>
          <div>
            <div className="flex items-center justify-between mb-2">
              <h4 className="text-sm font-medium text-gray-700">
                系统 Hosts 文件内容（备份）
              </h4>
              <button
                onClick={handleCopy}
                className="px-3 py-1.5 text-xs border border-gray-300 rounded hover:bg-gray-50 hover:border-gray-400 transition-colors flex items-center space-x-1.5"
              >
                {copied ? (
                  <>
                    <svg className="w-4 h-4 text-green-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                    </svg>
                    <span className="text-green-600">已复制</span>
                  </>
                ) : (
                  <>
                    <svg className="w-4 h-4 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                    </svg>
                    <span>复制</span>
                  </>
                )}
              </button>
            </div>
            <pre className="bg-gray-50 p-4 rounded border text-xs overflow-x-auto">
              {history.hosts_content}
            </pre>
          </div>
        </div>
      </div>
    </div>
  );
};
