import { useEffect, useState } from 'react';
import { apiRequest, errorMessage } from '../api';
import { Modal } from '../dialogs/Modal';
import type { AdminUserAreas as UserAreas, UserSummary } from '../types';

interface SavedNode {
  id?: string;
  type?: string;
  service?: string;
  function?: string;
}

const nodeLabels: Record<string, string> = {
  act: 'Trigger',
  react: 'Reaction',
  condition: 'Condition',
};

function formatDate(value: string) {
  return new Date(value).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' });
}

function savedNodes(config: unknown): SavedNode[] {
  if (!config || typeof config !== 'object') return [];
  const nodes = (config as { nodes?: unknown }).nodes;
  return Array.isArray(nodes) ? nodes.filter((node): node is SavedNode => !!node && typeof node === 'object') : [];
}

function AdminUserAreas({ token, user, onClose }: {
  token: string | null;
  user: UserSummary;
  onClose: () => void;
}) {
  const [data, setData] = useState<UserAreas | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    apiRequest<UserAreas>(`/api/admin/users/${encodeURIComponent(user.id)}/areas`, {}, token)
      .then((result) => {
        if (active) setData(result);
      })
      .catch((requestError) => {
        if (active) setError(errorMessage(requestError, 'Unable to load this user\'s AREA.'));
      });
    return () => {
      active = false;
    };
  }, [token, user.id]);

  return (
    <Modal labelledBy="user-areas-title" onClose={onClose}>
      <h2 className="dialog-title" id="user-areas-title">AREA of {user.name}</h2>
      <p className="block-message">{user.mail}. Third-party tokens are never shown.</p>
      {error && <p className="error" role="alert">{error}</p>}
      <p className="admin-status" role="status">
        {!data && !error && 'Loading AREA...'}
        {data && `${data.areas.length} AREA, ${data.areas.filter((area) => area.active).length} running.`}
      </p>
      {data && (
        <>
          <h3 className="admin-subtitle">Connected services</h3>
          {data.connections.length === 0 ? <p>No connected service.</p> : (
            <ul className="admin-list">
              {data.connections.map((connection) => (
                <li key={connection.provider}>
                  {connection.provider}, access valid until {formatDate(connection.expires_at)}
                </li>
              ))}
            </ul>
          )}
          <h3 className="admin-subtitle">AREA</h3>
          {data.areas.length === 0 ? <p>This user has no AREA.</p> : (
            <ul className="admin-areas">
              {data.areas.map((area) => {
                const nodes = savedNodes(area.config);
                return (
                  <li key={area.id} className="admin-area">
                    <h4>{area.name}</h4>
                    <p>
                      {area.active ? 'Running' : 'Stopped'}
                      {' · '}Services: {area.services.join(', ') || 'none'}
                      {' · '}Updated {formatDate(area.updated_at)}
                    </p>
                    {nodes.length > 0 && (
                      <ol className="admin-list">
                        {nodes.map((node, index) => (
                          <li key={node.id ?? index}>
                            {nodeLabels[node.type ?? ''] ?? node.type ?? 'Node'}: {node.service ?? '?'} · {node.function ?? '?'}
                          </li>
                        ))}
                      </ol>
                    )}
                    <details>
                      <summary>Saved definition</summary>
                      <pre className="admin-config">{JSON.stringify(area.config, null, 2)}</pre>
                    </details>
                  </li>
                );
              })}
            </ul>
          )}
        </>
      )}
      <div className="actions">
        <button type="button" className="btn btn-secondary" onClick={onClose}>Close</button>
      </div>
    </Modal>
  );
}

export { AdminUserAreas };
