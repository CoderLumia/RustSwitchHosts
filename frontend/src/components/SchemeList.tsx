import React from 'react';
import { useSchemesStore } from '../store/schemesStore';
import { SchemeItem } from './SchemeItem';
import { Button } from './common/Button';
import type { HostsScheme } from '../types/scheme';

interface SchemeListProps {
  onEdit?: (scheme: HostsScheme | null) => void;
}

export const SchemeList: React.FC<SchemeListProps> = ({ onEdit }) => {
  const { schemes, loading, fetchSchemes } = useSchemesStore();

  React.useEffect(() => {
    fetchSchemes();
  }, [fetchSchemes]);

  const handleCreate = () => {
    if (onEdit) {
      onEdit(null); // null 表示创建新方案
    }
  };

  const handleEdit = (scheme: HostsScheme) => {
    if (onEdit) {
      onEdit(scheme);
    }
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-gray-600">加载中...</div>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-2xl font-bold text-gray-800">Hosts 方案</h2>
        <Button onClick={handleCreate}>创建方案</Button>
      </div>
      {schemes.length === 0 ? (
        <div className="text-center py-12 text-gray-500">
          <p>暂无方案，点击"创建方案"按钮添加第一个方案</p>
        </div>
      ) : (
        <div className="space-y-4">
          {schemes.map((scheme) => (
            <SchemeItem key={scheme.id} scheme={scheme} onEdit={handleEdit} />
          ))}
        </div>
      )}
    </div>
  );
};
