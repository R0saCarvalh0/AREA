import { useCallback, useEffect, useState } from 'react';
import { apiRequest, errorMessage } from '../api';
import { Modal } from '../dialogs/Modal';
import type { AdminService } from '../types';

function AdminServices({ token, refreshKey, onChange }: {
  token: string | null;
  refreshKey: number;
  onChange: () => void;
}) {
  const [services, setServices] = useState<AdminService[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState<string | null>(null);
  const [serviceToDisable, setServiceToDisable] = useState<AdminService | null>(null);
  const [reason, setReason] = useState('');
  const [error, setError] = useState('');
  const [message, setMessage] = useState('');

  const loadServices = useCallback(async () => {
    setLoading(true);
    try {
      setServices(await apiRequest<AdminService[]>('/api/admin/services', {}, token));
      setError('');
    } catch (requestError) {
      setServices([]);
      setError(errorMessage(requestError, 'Unable to load services.'));
    } finally {
      setLoading(false);
    }
  }, [token]);

  useEffect(() => {
    void loadServices();
  }, [loadServices, refreshKey]);

  async function switchService(service: AdminService, text?: string) {
    setBusy(service.name);
    setMessage('');
    setError('');
    try {
      const result = await apiRequest<{ message: string }>(
        `/api/admin/services/${encodeURIComponent(service.name)}/switch`,
        { method: 'PATCH', body: text ? JSON.stringify({ message: text }) : undefined },
        token,
      );
      setMessage(`${service.label}: ${result.message}.`);
      onChange();
    } catch (requestError) {
      setError(errorMessage(requestError, 'Unable to update this service.'));
    } finally {
      setBusy(null);
    }
  }

  return (
    <section className="admin-services" aria-labelledby="admin-services-title">
      <h2 id="admin-services-title">Services ({services.length})</h2>
      {error && <p className="error" role="alert">{error}</p>}
      <p className="admin-status" role="status">
        {message || (loading && 'Loading services...') || (!error && services.length === 0 && 'No service registered.')}
      </p>
      {services.length > 0 && (
        <div className="admin-table" role="region" aria-label="Service list" tabIndex={0}>
          <table>
            <thead>
              <tr>
                <th scope="col">Service</th>
                <th scope="col">OAuth</th>
                <th scope="col">Running AREA</th>
                <th scope="col">Status</th>
                <th scope="col">Message</th>
                <th scope="col">Action</th>
              </tr>
            </thead>
            <tbody>
              {services.map((service) => (
                <tr key={service.name}>
                  <th scope="row">{service.label}</th>
                  <td>{service.auth_required ? 'Yes' : 'No'}</td>
                  <td>{service.running_areas}</td>
                  <td>
                    {service.disabled
                      ? `Disabled${service.disabled_at ? ` on ${new Date(service.disabled_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}` : ''}`
                      : 'Enabled'}
                  </td>
                  <td className="admin-message">{service.message ?? ''}</td>
                  <td>
                    <button
                      type="button"
                      className={service.disabled ? 'btn' : 'btn btn-danger'}
                      aria-label={`${service.disabled ? 'Enable' : 'Disable'} ${service.label}`}
                      aria-disabled={busy !== null}
                      onClick={() => {
                        if (busy) return;
                        if (service.disabled) {
                          void switchService(service);
                        } else {
                          setReason('');
                          setServiceToDisable(service);
                        }
                      }}
                    >
                      {service.disabled ? 'Enable' : 'Disable'}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {serviceToDisable && (
        <Modal labelledBy="disable-service-title" onClose={() => setServiceToDisable(null)}>
          <h2 className="dialog-title" id="disable-service-title">Disable {serviceToDisable.label}?</h2>
          <p className="block-message">
            {serviceToDisable.running_areas === 1
              ? '1 running AREA will be stopped.'
              : `${serviceToDisable.running_areas} running AREA will be stopped.`}
            {' '}No user will be able to activate an AREA or connect an account using this service until you enable it again.
          </p>
          <label className="field">
            <span className="field-label">Message (required)</span>
            <textarea
              rows={4}
              maxLength={500}
              required
              value={reason}
              onChange={(event) => setReason(event.target.value)}
            />
          </label>
          <div className="actions">
            <button type="button" className="btn btn-secondary" onClick={() => setServiceToDisable(null)}>
              Cancel
            </button>
            <button
              type="button"
              className="btn btn-danger"
              disabled={!reason.trim()}
              onClick={() => {
                setServiceToDisable(null);
                void switchService(serviceToDisable, reason.trim());
              }}
            >
              Disable service
            </button>
          </div>
        </Modal>
      )}
    </section>
  );
}

export { AdminServices };
