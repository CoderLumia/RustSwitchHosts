import React, { useState } from 'react';
import { useSchemesStore } from '../store/schemesStore';
import { ConfirmDialog } from './common/ConfirmDialog';
import type { HostsScheme } from '../types/scheme';

interface SidebarProps {
  selectedId: string | null; // null 表示选中"系统 Hosts"
  onSelect: (id: string | null) => void;
  onToggle: (id: string, enabled: boolean) => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  selectedId,
  onSelect,
  onToggle,
}) => {
  const { schemes, loading, fetchSchemes, toggleScheme, deleteScheme, updateScheme, createScheme } = useSchemesStore();
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState('');
  const [creatingNew, setCreatingNew] = useState(false);
  const [newSchemeName, setNewSchemeName] = useState('');
  const [deleteConfirm, setDeleteConfirm] = useState<{ isOpen: boolean; schemeId: string | null; schemeName: string }>({
    isOpen: false,
    schemeId: null,
    schemeName: '',
  });

  React.useEffect(() => {
    fetchSchemes();
  }, [fetchSchemes]);

  // 如果正在编辑的方案被启用了，取消编辑状态
  React.useEffect(() => {
    if (editingId) {
      const scheme = schemes.find(s => s.id === editingId);
      if (scheme && scheme.enabled) {
        setEditingId(null);
        setEditingName('');
      }
    }
  }, [schemes, editingId]);

  const handleToggle = async (scheme: HostsScheme, enabled: boolean, e: React.ChangeEvent<HTMLInputElement>) => {
    e.stopPropagation();
    await toggleScheme(scheme.id, enabled);
    onToggle(scheme.id, enabled);
  };

  const handleEditName = (scheme: HostsScheme, e: React.MouseEvent) => {
    e.stopPropagation();
    setEditingId(scheme.id);
    setEditingName(scheme.name);
  };

  const handleSaveName = async (id: string) => {
    if (editingName.trim()) {
      await updateScheme(id, { name: editingName.trim() });
    }
    setEditingId(null);
    setEditingName('');
  };

  const handleCancelEdit = () => {
    setEditingId(null);
    setEditingName('');
  };

  const handleDeleteClick = (id: string) => {
    const scheme = schemes.find(s => s.id === id);
    if (!scheme) {
      return;
    }

    // 如果方案已启用，直接返回（按钮已禁用，理论上不会触发）
    if (scheme.enabled) {
      return;
    }

    // 打开确认对话框
    setDeleteConfirm({
      isOpen: true,
      schemeId: id,
      schemeName: scheme.name,
    });
  };

  const handleDeleteConfirm = async () => {
    if (!deleteConfirm.schemeId) return;

    try {
      await deleteScheme(deleteConfirm.schemeId);
      if (selectedId === deleteConfirm.schemeId) {
        onSelect(null);
      }
      setDeleteConfirm({ isOpen: false, schemeId: null, schemeName: '' });
    } catch (error) {
      console.error('Failed to delete scheme:', error);
      alert('删除方案失败：' + String(error));
      setDeleteConfirm({ isOpen: false, schemeId: null, schemeName: '' });
    }
  };

  const handleDeleteCancel = () => {
    setDeleteConfirm({ isOpen: false, schemeId: null, schemeName: '' });
  };

  const handleCreateNew = () => {
    setCreatingNew(true);
    setNewSchemeName('');
  };

  const handleSaveNew = async () => {
    if (newSchemeName.trim()) {
      try {
        const newScheme = await createScheme(newSchemeName.trim(), '127.0.0.1 localhost');
        setCreatingNew(false);
        setNewSchemeName('');
        // 刷新列表以确保数据同步
        await fetchSchemes();
        // 自动选中新创建的方案
        if (newScheme?.id) {
          onSelect(newScheme.id);
        }
      } catch (error) {
        console.error('Failed to create scheme:', error);
        alert('创建方案失败：' + String(error));
        // 创建失败时保持输入框打开，让用户重试
      }
    } else {
      // 如果名称为空，直接取消
      setCreatingNew(false);
      setNewSchemeName('');
    }
  };

  return (
    <div className="w-64 bg-white border-r border-gray-200 h-full flex flex-col">
      {/* 系统 Hosts */}
      <div
        className={`px-4 py-3 cursor-pointer transition-all duration-150 ${
          selectedId === null
            ? 'bg-blue-50 text-blue-700 border-l-4 border-blue-500'
            : 'text-gray-700 hover:bg-gray-50'
        }`}
        onClick={() => onSelect(null)}
      >
        <div className="flex items-center space-x-3">
          <svg
            className="w-5 h-5 flex-shrink-0"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z"
            />
          </svg>
          <span className="text-sm font-medium">系统 Hosts</span>
        </div>
      </div>

      {/* 方案列表 */}
      <div className="flex-1 overflow-y-auto">
        {loading ? (
          <div className="flex items-center justify-center py-8">
            <div className="text-gray-400 text-sm">加载中...</div>
          </div>
        ) : (
          <div className="py-2">
            {schemes.map((scheme) => (
              <div
                key={scheme.id}
                className={`mx-2 mb-1 rounded-lg transition-all duration-150 cursor-pointer ${
                  selectedId === scheme.id
                    ? 'bg-blue-50 border border-blue-200'
                    : 'hover:bg-gray-50 border border-transparent'
                }`}
                onClick={() => onSelect(scheme.id)}
              >
                <div className="px-3 py-2.5">
                  {editingId === scheme.id ? (
                    <input
                      type="text"
                      value={editingName}
                      onChange={(e) => setEditingName(e.target.value)}
                      onBlur={() => handleSaveName(scheme.id)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') {
                          handleSaveName(scheme.id);
                        } else if (e.key === 'Escape') {
                          handleCancelEdit();
                        }
                      }}
                      className="w-full px-2 py-1 text-sm border border-blue-400 rounded focus:outline-none focus:ring-1 focus:ring-blue-500 bg-white"
                      autoFocus
                      onClick={(e) => e.stopPropagation()}
                    />
                  ) : (
                    <div className="flex items-center justify-between">
                      <div className="flex items-center space-x-2 flex-1 min-w-0">
                        <svg
                          className="w-4 h-4 text-gray-400 flex-shrink-0"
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
                        <span className="text-sm font-medium text-gray-800 truncate">
                          {scheme.name}
                        </span>
                      </div>
                      <div className="flex items-center space-x-1 ml-2 flex-shrink-0">
                        {!scheme.enabled && (
                          <button
                            onClick={(e) => handleEditName(scheme, e)}
                            onMouseDown={(e) => e.stopPropagation()}
                            className="p-1.5 text-gray-400 hover:text-blue-600 hover:bg-blue-50 rounded transition-colors"
                            title="编辑名称"
                          >
                            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                            </svg>
                          </button>
                        )}
                        {!scheme.enabled && (
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              e.preventDefault();
                              handleDeleteClick(scheme.id);
                            }}
                            className="p-1.5 text-gray-400 hover:text-red-600 hover:bg-red-50 rounded transition-colors"
                            title="删除方案"
                          >
                            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                            </svg>
                          </button>
                        )}
                      </div>
                    </div>
                  )}
                  <div className="flex items-center justify-between mt-2">
                    <span className={`text-xs ${
                      scheme.enabled ? 'text-green-600' : 'text-gray-400'
                    }`}>
                      {scheme.enabled ? '已启用' : '未启用'}
                    </span>
                    <label 
                      className="relative inline-flex items-center cursor-pointer"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <input
                        type="checkbox"
                        checked={scheme.enabled}
                        onChange={(e) => handleToggle(scheme, e.target.checked, e)}
                        className="sr-only peer"
                      />
                      <div className="w-9 h-5 bg-gray-200 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-blue-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-blue-500"></div>
                    </label>
                  </div>
                </div>
              </div>
            ))}

            {/* 新建方案 */}
            {creatingNew ? (
              <div className="mx-2 px-3 py-2.5 border-t border-gray-100">
                <input
                  type="text"
                  value={newSchemeName}
                  onChange={(e) => setNewSchemeName(e.target.value)}
                  onBlur={() => {
                    // 失焦时，如果有内容则创建，否则取消
                    if (newSchemeName.trim()) {
                      handleSaveNew();
                    } else {
                      setCreatingNew(false);
                      setNewSchemeName('');
                    }
                  }}
                  onKeyDown={(e) => {
                    // 按 Enter 创建，Escape 取消
                    if (e.key === 'Enter' && newSchemeName.trim()) {
                      e.preventDefault();
                      handleSaveNew();
                    } else if (e.key === 'Escape') {
                      e.preventDefault();
                      setCreatingNew(false);
                      setNewSchemeName('');
                    }
                  }}
                  placeholder="输入方案名称"
                  className="w-full px-3 py-2 text-sm border border-blue-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500 bg-white"
                  autoFocus
                />
              </div>
            ) : (
              <div className="px-3 py-2 border-t border-gray-100">
                <button
                  onClick={handleCreateNew}
                  className="w-full px-3 py-2 text-sm text-gray-700 bg-white border border-gray-300 rounded-lg hover:bg-gray-50 hover:border-gray-400 transition-colors flex items-center justify-center space-x-1.5"
                >
                  <svg
                    className="w-4 h-4 text-gray-500"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth={2}
                      d="M12 4v16m8-8H4"
                    />
                  </svg>
                  <span>新建方案</span>
                </button>
              </div>
            )}
          </div>
        )}
      </div>

      {/* 删除确认对话框 */}
      <ConfirmDialog
        isOpen={deleteConfirm.isOpen}
        title="删除方案"
        message={`确定要删除方案"${deleteConfirm.schemeName}"吗？此操作无法撤销。`}
        confirmText="删除"
        cancelText="取消"
        onConfirm={handleDeleteConfirm}
        onCancel={handleDeleteCancel}
      />
    </div>
  );
};
