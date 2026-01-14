import React, { useState, useEffect, useRef } from 'react';
import { hostsApi } from '../api/hosts';
import { useSchemesStore } from '../store/schemesStore';
import type { HostsScheme } from '../types/scheme';

interface HostsContentViewerProps {
  selectedId: string | null; // null 表示显示系统 Hosts
  selectedScheme: HostsScheme | null;
}

export const HostsContentViewer: React.FC<HostsContentViewerProps> = ({
  selectedId,
  selectedScheme,
}) => {
  const { updateScheme, schemes } = useSchemesStore();
  const [content, setContent] = useState('');
  const [loading, setLoading] = useState(false);
  const [lines, setLines] = useState<Array<{ number: number; ip: string; hostname: string; fullLine: string; isComment: boolean; isEmpty: boolean }>>([]);
  const [stats, setStats] = useState({ lineCount: 0, fileSize: 0 });
  const [isEditing, setIsEditing] = useState(false);

  const isSystemHosts = selectedId === null;
  const canEdit = !isSystemHosts && selectedScheme && !selectedScheme.enabled;

  useEffect(() => {
    loadContent();
    setIsEditing(false);
  }, [selectedId, selectedScheme?.id]);

  // 当方案内容更新时刷新（但不重置编辑状态）
  useEffect(() => {
    if (selectedScheme && !isEditing && !isSystemHosts) {
      setContent(selectedScheme.content);
      parseContent(selectedScheme.content);
    }
  }, [selectedScheme?.content, isEditing, isSystemHosts]);

  // 监听方案启用状态变化，如果当前显示系统 Hosts，则重新加载
  const schemesEnabledState = schemes.map(s => `${s.id}:${s.enabled}`).join(',');
  const prevSchemesStateRef = useRef<string>('');
  
  useEffect(() => {
    if (isSystemHosts && schemesEnabledState !== prevSchemesStateRef.current) {
      prevSchemesStateRef.current = schemesEnabledState;
      // 当任何方案的 enabled 状态改变时，重新加载系统 Hosts
      // 使用 setTimeout 确保后端操作完成后再读取
      const timer = setTimeout(() => {
        loadContent();
      }, 300);
      return () => clearTimeout(timer);
    } else if (!isSystemHosts) {
      prevSchemesStateRef.current = schemesEnabledState;
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [schemesEnabledState, isSystemHosts]);

  const loadContent = async () => {
    setLoading(true);
    try {
      let contentToShow = '';
      
      if (isSystemHosts) {
        // 显示系统 Hosts
        contentToShow = await hostsApi.read();
      } else if (selectedScheme) {
        // 显示方案内容
        contentToShow = selectedScheme.content;
      }

      setContent(contentToShow);
      parseContent(contentToShow);
    } catch (error) {
      console.error('Failed to load content:', error);
      setContent('加载失败');
      setLines([]);
      setStats({ lineCount: 0, fileSize: 0 });
    } finally {
      setLoading(false);
    }
  };

  const parseContent = (text: string) => {
    const contentLines = text.split('\n');
    const parsedLines: Array<{ number: number; ip: string; hostname: string; fullLine: string; isComment: boolean; isEmpty: boolean }> = [];
    
    contentLines.forEach((line, index) => {
      const trimmed = line.trim();
      const isEmpty = trimmed === '';
      const isComment = trimmed.startsWith('#');
      
      if (isSystemHosts) {
        // 系统 Hosts：显示所有行，包括注释和空行
        if (isEmpty) {
          parsedLines.push({
            number: index + 1,
            ip: '',
            hostname: '',
            fullLine: '',
            isComment: false,
            isEmpty: true,
          });
        } else if (isComment) {
          parsedLines.push({
            number: index + 1,
            ip: '',
            hostname: '',
            fullLine: line,
            isComment: true,
            isEmpty: false,
          });
        } else {
          // 解析 IP 和主机名
          const parts = trimmed.split(/\s+/);
          if (parts.length >= 2) {
            const ip = parts[0];
            const hostname = parts.slice(1).join(' ');
            parsedLines.push({
              number: index + 1,
              ip,
              hostname,
              fullLine: line,
              isComment: false,
              isEmpty: false,
            });
          } else {
            // 无法解析的行，也显示
            parsedLines.push({
              number: index + 1,
              ip: '',
              hostname: '',
              fullLine: line,
              isComment: false,
              isEmpty: false,
            });
          }
        }
      } else {
        // 方案内容：只显示有效的 hosts 条目（跳过空行和注释，但保留 SwitchHosts 标记）
        if (isEmpty || (isComment && !trimmed.includes('SwitchHosts'))) {
          return;
        }

        if (isComment && trimmed.includes('SwitchHosts')) {
          // SwitchHosts 标记行
          parsedLines.push({
            number: index + 1,
            ip: '',
            hostname: '',
            fullLine: line,
            isComment: true,
            isEmpty: false,
          });
        } else {
          // 解析 IP 和主机名
          const parts = trimmed.split(/\s+/);
          if (parts.length >= 2) {
            const ip = parts[0];
            const hostname = parts.slice(1).join(' ');
            parsedLines.push({
              number: index + 1,
              ip,
              hostname,
              fullLine: line,
              isComment: false,
              isEmpty: false,
            });
          }
        }
      }
    });

    setLines(parsedLines);
    setStats({
      lineCount: contentLines.length,
      fileSize: new Blob([text]).size,
    });
  };

  const handleSave = async () => {
    if (!selectedScheme || isSystemHosts) return;
    
    try {
      await updateScheme(selectedScheme.id, { content });
      setIsEditing(false);
      // 重新解析内容
      parseContent(content);
    } catch (error) {
      console.error('Failed to save scheme:', error);
      alert('保存失败：' + String(error));
    }
  };

  const handleCancel = () => {
    // 恢复原始内容
    if (selectedScheme) {
      setContent(selectedScheme.content);
      parseContent(selectedScheme.content);
    }
    setIsEditing(false);
  };

  const displayTitle = isSystemHosts ? '系统 Hosts' : selectedScheme?.name || '方案';

  return (
    <div className="flex flex-col h-full bg-white">
      {/* 标题栏 */}
      <div className="flex items-center justify-between px-6 py-3 border-b border-gray-200 bg-gray-50">
        <div className="flex items-center space-x-3">
          <svg
            className="w-5 h-5 text-gray-600"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
            />
          </svg>
          <h2 className="text-base font-semibold text-gray-800">{displayTitle}</h2>
          {!isSystemHosts && selectedScheme && (
            <span className={`text-xs px-2 py-0.5 rounded-full ${
              selectedScheme.enabled 
                ? 'bg-green-100 text-green-700' 
                : 'bg-gray-100 text-gray-600'
            }`}>
              {selectedScheme.enabled ? '已启用' : '未启用'}
            </span>
          )}
        </div>
        <div className="flex items-center space-x-2">
          {canEdit && !isEditing && (
            <button
              onClick={() => setIsEditing(true)}
              className="px-3 py-1.5 text-sm text-blue-600 hover:bg-blue-50 rounded-lg transition-colors"
            >
              编辑
            </button>
          )}
          {canEdit && isEditing && (
            <>
              <button
                onClick={handleCancel}
                className="px-3 py-1.5 text-sm text-gray-600 hover:bg-gray-100 rounded-lg transition-colors"
              >
                取消
              </button>
              <button
                onClick={handleSave}
                className="px-3 py-1.5 text-sm font-medium text-blue-600 bg-white border border-blue-300 rounded-lg hover:bg-blue-50 hover:border-blue-400 transition-colors"
              >
                保存
              </button>
            </>
          )}
          {!canEdit && !isSystemHosts && (
            <span className="text-xs text-gray-500">方案已启用，无法编辑</span>
          )}
        </div>
      </div>

      {/* 内容区域 */}
      <div className="flex-1 overflow-y-auto">
        {loading ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-gray-500">加载中...</div>
          </div>
        ) : isEditing && canEdit ? (
          <div className="h-full">
            <textarea
              value={content}
              onChange={(e) => setContent(e.target.value)}
              className="w-full h-full p-6 font-mono text-sm border-0 focus:outline-none resize-none"
              placeholder="输入 hosts 内容..."
            />
          </div>
        ) : lines.length === 0 ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-gray-500">暂无内容</div>
          </div>
        ) : (
          <div className="px-6 py-3">
            <div className="font-mono text-sm">
              {lines.map((line, index) => {
                if (line.isEmpty) {
                  return (
                    <div key={index} className="py-0.5">
                      <span className="text-gray-300 mr-5 w-10 text-right inline-block text-xs">
                        {line.number}
                      </span>
                    </div>
                  );
                }
                
                if (line.isComment) {
                  return (
                    <div
                      key={index}
                      className="flex items-center py-1 hover:bg-gray-50 rounded px-2 transition-colors"
                    >
                      <span className="text-gray-300 mr-5 w-10 text-right text-xs">
                        {line.number}
                      </span>
                      <span className="text-gray-500 text-xs">{line.fullLine}</span>
                    </div>
                  );
                }
                
                return (
                  <div
                    key={index}
                    className="flex items-center py-1.5 hover:bg-gray-50 rounded px-2 transition-colors group"
                  >
                    <span className="text-gray-400 mr-5 w-10 text-right text-xs">
                      {line.number}
                    </span>
                    {line.ip && (
                      <span className="text-blue-600 mr-4 font-medium">
                        {line.ip}
                      </span>
                    )}
                    <span className="text-gray-800">{line.hostname || line.fullLine}</span>
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </div>

      {/* 状态栏 */}
      <div className="px-6 py-2 border-t border-gray-200 bg-gray-50">
        <div className="flex items-center justify-between text-xs text-gray-500">
          <span>{stats.lineCount} 行</span>
          <span>{(stats.fileSize / 1024).toFixed(1)} kB</span>
        </div>
      </div>
    </div>
  );
};
