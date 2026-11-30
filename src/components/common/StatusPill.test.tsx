import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { StatusPill } from './StatusPill';

describe('StatusPill', () => {
  it('renders draft status with correct styling', () => {
    render(<StatusPill status="draft" />);
    const pill = screen.getByText('Draft');
    expect(pill).toBeInTheDocument();
    expect(pill).toHaveClass('bg-gray-100');
  });

  it('renders paid status with green styling', () => {
    render(<StatusPill status="paid" />);
    const pill = screen.getByText('Paid');
    expect(pill).toBeInTheDocument();
    expect(pill).toHaveClass('bg-green-100');
  });

  it('renders void status with red styling', () => {
    render(<StatusPill status="void" />);
    const pill = screen.getByText('Voided');
    expect(pill).toBeInTheDocument();
    expect(pill).toHaveClass('bg-red-100');
  });

  it('renders custom className', () => {
    render(<StatusPill status="sent" className="my-custom-class" />);
    const pill = screen.getByText('Sent');
    expect(pill).toHaveClass('my-custom-class');
  });

  it('capitalizes status text', () => {
    render(<StatusPill status="partial" />);
    expect(screen.getByText('Partial')).toBeInTheDocument();
  });
});