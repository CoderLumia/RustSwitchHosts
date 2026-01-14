import React, { useState, useEffect } from 'react';
import { hostsApi } from '../api/hosts';
import { Button } from './common/Button';

export const HostsViewer: React.FC = () => {
  const [content, setContent] = useState('');
  const [loading, setLoading] = useState(false);

  const handleRefresh = async () => {
    setLoading(true);
    try {
      const data = await hostsApi.read();
      console.log('Hosts file read successfully, length:', data.length);
      setContent(data);
    } catch (error) {
      console.error('Failed to read hosts file:', error);
      const errorMsg = error instanceof Error ? error.message : String(error);
      setContent(`错误: ${errorMsg}`);
      alert(`读取 hosts 文件失败: ${errorMsg}\n\n请检查权限或查看控制台获取详细信息`);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    handleRefresh();
  }, []);

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-2xl font-bold text-gray-800">Hosts 文件内容</h2>
        <Button onClick={handleRefresh} loading={loading}>
          刷新
        </Button>
      </div>
      <div className="bg-gray-50 rounded-lg p-4 border">
        <pre className="whitespace-pre-wrap text-sm font-mono text-gray-800">
          {content || '文件为空或无法读取'}
        </pre>
      </div>
    </div>
  );
};
