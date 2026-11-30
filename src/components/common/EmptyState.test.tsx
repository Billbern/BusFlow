import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { EmptyState, DocumentsEmpty } from './EmptyState';
import { Plus } from 'lucide-react';

describe('EmptyState', () => {
  it('renders title and description', () => {
    render(<EmptyState icon={<Plus />} title="No documents" description="Create one" />);
    expect(screen.getByText('No documents')).toBeInTheDocument();
    expect(screen.getByText('Create one')).toBeInTheDocument();
  });

  it('renders action button when provided', () => {
    const onClick = vi.fn();
    render(
      <EmptyState
        icon={<Plus />}
        title="No documents"
        description="Create one"
        actionLabel="Create"
        actionOnClick={onClick}
      />
    );
    const button = screen.getByText('Create');
    expect(button).toBeInTheDocument();
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledTimes(1);
  });
});

describe('DocumentsEmpty', () => {
  it('renders documents empty state with create action', () => {
    const onCreate = vi.fn();
    render(<DocumentsEmpty onCreate={onCreate} />);
    expect(screen.getByText('No documents yet.')).toBeInTheDocument();
    expect(screen.getByText('Create your first document to get started.')).toBeInTheDocument();
    const button = screen.getByText('Create Document');
    fireEvent.click(button);
    expect(onCreate).toHaveBeenCalledTimes(1);
  });
});