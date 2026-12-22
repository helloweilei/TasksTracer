import type { BoardColumn } from '@/types/domain';

const DEFAULT_COLUMN_COLORS: Record<string, string> = {
  todo: '#94A3B8',
  in_progress: '#3B82F6',
  in_review: '#8B5CF6',
  done: '#10B981',
};

const CUSTOM_COLUMN_COLORS = ['#06B6D4', '#F59E0B', '#EC4899', '#6366F1'];

export function boardColumnColor(column: BoardColumn): string {
  const colorIndex = Array.from(column.status).reduce(
    (hash, character) => hash + character.charCodeAt(0),
    0,
  );
  return (
    column.color ||
    DEFAULT_COLUMN_COLORS[column.status] ||
    CUSTOM_COLUMN_COLORS[colorIndex % CUSTOM_COLUMN_COLORS.length]
  );
}
