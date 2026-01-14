import React from 'react';
import { useSchemesStore } from '../store/schemesStore';
import type { HostsScheme } from '../types/scheme';

interface SchemeItemProps {
  scheme: HostsScheme;
  onEdit?: (scheme: HostsScheme) => void;
}

export const SchemeItem: React.FC<SchemeItemProps> = ({ scheme, onEdit }) => {
  const { toggleScheme, deleteScheme } = useSchemesStore();

  const handleToggle = () => {
    toggleScheme(scheme.id, !scheme.enabled);
  };

  const handleDelete = () => {
    if (window.confirm(`确定要删除方案"${scheme.name}"吗？`)) {
      deleteScheme(scheme.id);
    }
  };

  const handleEdit = () => {
    if (onEdit) {
      onEdit(scheme);
    }
  };

  const handleNameClick = () => {
    if (onEdit) {
      onEdit(scheme);
    }
  };

  return (
    <div className="border rounded-lg p-4 hover:shadow-md transition-shadow">
      <div className="flex items-center justify-between">
        <div className="flex-1">
          <div className="flex items-center space-x-3">
            <h3 
              className="text-lg font-semibold text-gray-800 cursor-pointer hover:text-blue-600"
              onClick={handleNameClick}
              title="点击编辑方案"
            >
              {scheme.name}
            </h3>
            {scheme.enabled && (
              <span className="px-2 py-1 bg-green-100 text-green-800 text-xs rounded">
                已启用
              </span>
            )}
          </div>
          {scheme.description && (
            <p className="text-sm text-gray-600 mt-1">{scheme.description}</p>
          )}
          <p className="text-xs text-gray-400 mt-2">
            创建时间: {new Date(scheme.created_at).toLocaleString()}
          </p>
        </div>
        <div className="flex items-center space-x-2">
          <button
            onClick={handleEdit}
            className="px-3 py-1 bg-blue-100 text-blue-800 rounded text-sm font-medium hover:bg-blue-200"
            title="编辑方案"
          >
            编辑
          </button>
          <button
            onClick={handleToggle}
            className={`px-3 py-1 rounded text-sm font-medium ${
              scheme.enabled
                ? 'bg-yellow-100 text-yellow-800 hover:bg-yellow-200'
                : 'bg-green-100 text-green-800 hover:bg-green-200'
            }`}
          >
            {scheme.enabled ? '停用' : '启用'}
          </button>
          <button
            onClick={handleDelete}
            className="px-3 py-1 bg-red-100 text-red-800 rounded text-sm font-medium hover:bg-red-200"
          >
            删除
          </button>
        </div>
      </div>
    </div>
  );
};
