import React, { useState, useEffect } from 'react';
import { useSchemesStore } from '../store/schemesStore';
import type { HostsScheme } from '../types/scheme';

interface SchemeEditorProps {
  scheme: HostsScheme | null;
  onClose: () => void;
}

export const SchemeEditor: React.FC<SchemeEditorProps> = ({ scheme, onClose }) => {
  const { updateScheme, createScheme, fetchSchemes } = useSchemesStore();
  const [name, setName] = useState('');
  const [content, setContent] = useState('');
  const [description, setDescription] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (scheme) {
      setName(scheme.name);
      setContent(scheme.content);
      setDescription(scheme.description || '');
    } else {
      // 创建新方案时，设置默认值
      setName('');
      setContent('127.0.0.1 localhost');
      setDescription('');
    }
  }, [scheme]);

  const handleSave = async () => {
    if (!name.trim()) {
      alert('请输入方案名称');
      return;
    }
    if (!content.trim()) {
      alert('请输入 hosts 内容');
      return;
    }

    setSaving(true);
    try {
      if (scheme) {
        await updateScheme(scheme.id, { name, content, description });
      } else {
        await createScheme(name, content, description);
      }
      // 刷新列表
      await fetchSchemes();
      onClose();
    } catch (error) {
      console.error('Failed to save scheme:', error);
      alert('保存失败：' + String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-4">
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-1">
          方案名称
        </label>
        <input
          type="text"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="输入方案名称"
          className="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:ring-2 focus:ring-blue-500"
        />
      </div>
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-1">
          Hosts 内容
        </label>
        <textarea
          value={content}
          onChange={(e) => setContent(e.target.value)}
          placeholder="输入 hosts 内容，例如：&#10;127.0.0.1 localhost&#10;127.0.0.1 example.com"
          rows={20}
          className="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:ring-2 focus:ring-blue-500 font-mono text-sm"
        />
      </div>
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-1">
          描述（可选）
        </label>
        <input
          type="text"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder="输入方案描述"
          className="w-full px-3 py-2 border border-gray-300 rounded focus:outline-none focus:ring-2 focus:ring-blue-500"
        />
      </div>
      <div className="flex justify-end space-x-3">
        <button
          onClick={onClose}
          className="px-4 py-2 bg-gray-200 text-gray-800 rounded font-medium hover:bg-gray-300"
        >
          取消
        </button>
        <button
          onClick={handleSave}
          disabled={saving}
          className="px-4 py-2 bg-blue-500 text-white rounded font-medium hover:bg-blue-600 disabled:opacity-50 disabled:cursor-not-allowed"
        >
          {saving ? '保存中...' : '保存'}
        </button>
      </div>
    </div>
  );
};
