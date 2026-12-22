import { useEffect, useState } from 'react';
import { apiRequest, errorMessage } from '../api';
import type { AdminAction } from '../types';

const pageSize = 20;

const actionLabels: Record<string, string> = {
  block: 'Blocked',
  unblock: 'Unblocked',
  disable_service: 'Disabled service',
  enable_service: 'Enabled service',
};

function AdminHistory({ token, refreshKey }: { token: string | null; refreshKey: number }) {
  const [actions, setActions] = useState<AdminAction[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const pageCount = Math.max(1, Math.ceil(total / pageSize));

  useEffect(() => {
    let active = true;
    setLoading(true);
    Promise.all([
      apiRequest<{ value: number }>('/api/admin/actions/count', {}, token),
      apiRequest<AdminAction[]>('/api/admin/actions/list', {
        method: 'POST',
        body: JSON.stringify({ begin: page * pageSize, end: (page + 1) * pageSize }),
      }, token),
    ])
      .then(([count, list]) => {
        if (!active) return;
        setTotal(count.value);
        setActions(list);
        setError('');
      })
      .catch((requestError) => {
        if (!active) return;
        setActions([]);
        setError(errorMessage(requestError, 'Unable to load the history.'));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [page, refreshKey, token]);

  return (
    <section className="admin-history" aria-labelledby="admin-history-title">
      <h2 id="admin-history-title">Action history ({total})</h2>
      {error && <p className="error" role="alert">{error}</p>}
      <p className="admin-status" role="status">
        {(loading && 'Loading history...') || (!error && actions.length === 0 && 'No action recorded yet.')}
      </p>
      {actions.length > 0 && (
        <div className="admin-table" role="region" aria-label="Action history" tabIndex={0}>
          <table>
            <thead>
              <tr>
                <th scope="col">Date</th>
                <th scope="col">Admin</th>
                <th scope="col">Action</th>
                <th scope="col">Target</th>
                <th scope="col">Message</th>
              </tr>
            </thead>
            <tbody>
              {actions.map((action) => (
                <tr key={action.id}>
                  <td>
                    {new Date(action.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}
                  </td>
                  <td>{action.admin_mail}</td>
                  <td>{actionLabels[action.action] ?? action.action}</td>
                  <td>{action.target_mail ?? action.target_service ?? ''}</td>
                  <td className="admin-message">{action.message ?? ''}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {pageCount > 1 && (
        <nav className="admin-pagination" aria-label="History pages">
          <button type="button" className="btn btn-secondary" disabled={page === 0} onClick={() => setPage(page - 1)}>
            Previous
          </button>
          <span>Page {page + 1} of {pageCount}</span>
          <button
            type="button"
            className="btn btn-secondary"
            disabled={page + 1 >= pageCount}
            onClick={() => setPage(page + 1)}
          >
            Next
          </button>
        </nav>
      )}
    </section>
  );
}

export { AdminHistory };
