import * as React from 'react';

type ToastProps = {
  id: string;
  title?: string;
  description?: string;
  variant?: 'default' | 'destructive' | 'success';
  action?: React.ReactNode;
};

type ToastActionElement = React.ReactNode;

const TOAST_LIMIT = 5;
const TOAST_REMOVE_DELAY = 5000;

type ToasterToast = ToastProps & {
  createdAt: number;
};

type ActionType = {
  ADD: 'ADD';
  UPDATE: 'UPDATE';
  DISMISS: 'DISMISS';
  REMOVE: 'REMOVE';
};

type State = {
  toasts: ToasterToast[];
};

type Action =
  | { type: ActionType['ADD']; toast: ToasterToast }
  | { type: ActionType['UPDATE']; toast: Partial<ToasterToast> & { id: string } }
  | { type: ActionType['DISMISS']; toastId?: string }
  | { type: ActionType['REMOVE']; toastId: string };

let count = 0;
function genId() {
  count = (count + 1) % Number.MAX_SAFE_INTEGER;
  return count.toString();
}

const reducer = (state: State, action: Action): State => {
  switch (action.type) {
    case 'ADD':
      return {
        ...state,
        toasts: [action.toast, ...state.toasts].slice(0, TOAST_LIMIT),
      };
    case 'UPDATE':
      return {
        ...state,
        toasts: state.toasts.map((t) =>
          t.id === action.toast.id ? { ...t, ...action.toast } : t
        ),
      };
    case 'DISMISS': {
      const { toastId } = action;
      if (toastId) {
        return {
          ...state,
          toasts: state.toasts.map((t) =>
            t.id === toastId ? { ...t, open: false } : t
          ),
        };
      }
      return {
        ...state,
        toasts: state.toasts.map((t) => ({ ...t, open: false })),
      };
    }
    case 'REMOVE':
      return {
        ...state,
        toasts: state.toasts.filter((t) => t.id !== action.toastId),
      };
  }
};

function useToast() {
  const [state, dispatch] = React.useReducer(reducer, { toasts: [] });

  const toast = React.useCallback(
    ({ ...props }: Omit<ToastProps, 'id'>) => {
      const id = genId();
      const createdAt = Date.now();
      dispatch({ type: 'ADD', toast: { ...props, id, createdAt } });
      return {
        id,
        dismiss: () => dispatch({ type: 'DISMISS', toastId: id }),
        update: (props: Partial<ToasterToast>) =>
          dispatch({ type: 'UPDATE', toast: { ...props, id } }),
      };
    },
    []
  );

  return {
    toast,
    dismiss: (id: string) => dispatch({ type: 'DISMISS', toastId: id }),
    toasts: state.toasts,
  };
}

export { useToast, type ToastProps };