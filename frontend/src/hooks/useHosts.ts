import { useState, useEffect } from 'react';
import { hostsApi } from '../api/hosts';

export const useHosts = () => {
  const [content, setContent] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const read = async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await hostsApi.read();
      setContent(data);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const write = async (newContent: string) => {
    setLoading(true);
    setError(null);
    try {
      await hostsApi.write(newContent);
      setContent(newContent);
    } catch (err) {
      setError(String(err));
      throw err;
    } finally {
      setLoading(false);
    }
  };

  const checkPermission = async () => {
    try {
      return await hostsApi.checkPermission();
    } catch (err) {
      setError(String(err));
      return false;
    }
  };

  useEffect(() => {
    read();
  }, []);

  return {
    content,
    loading,
    error,
    read,
    write,
    checkPermission,
  };
};
