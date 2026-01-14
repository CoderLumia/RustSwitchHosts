import { useSchemesStore } from '../store/schemesStore';

export const useSchemes = () => {
  const {
    schemes,
    loading,
    error,
    fetchSchemes,
    createScheme,
    updateScheme,
    deleteScheme,
    toggleScheme,
  } = useSchemesStore();

  return {
    schemes,
    loading,
    error,
    fetchSchemes,
    createScheme,
    updateScheme,
    deleteScheme,
    toggleScheme,
  };
};
