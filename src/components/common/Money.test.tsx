import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { Money } from './Money';

describe('Money', () => {
  it('formats cents as currency', () => {
    render(<Money cents={1000} currency="USD" exponent={2} />);
    expect(screen.getByText('$10.00')).toBeInTheDocument();
  });

  it('formats zero cents', () => {
    render(<Money cents={0} />);
    expect(screen.getByText('$0.00')).toBeInTheDocument();
  });

  it('applies custom className', () => {
    render(<Money cents={1000} className="text-red" />);
    expect(screen.getByText('$10.00')).toHaveClass('text-red');
  });

  it('formats GHS currency', () => {
    render(<Money cents={2500} currency="GHS" exponent={2} />);
    const text = screen.getByText(/25\.00/).textContent;
    expect(text).toContain('25.00');
    expect(text).toContain('GHS');
  });
});