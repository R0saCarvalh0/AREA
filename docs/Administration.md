# Administration area

The administration area lets an administrator list, search, filter, block and unblock users from the web client, and read the history of these actions. It also lets them inspect a user's AREA, and disable and enable services. It covers the `ENG-ADMIN` feature: section 6 lists what is done and what is missing.

## 1. Access

| Visitor | Result when opening `/admin` |
| --- | --- |
| Not logged in | Redirected to `/login` |
| Normal user | Redirected to `/dashboard` |
| Administrator | The administration page |

Administrators use the same login page as everyone else. After login, they are sent to `/admin`, and an "Admin" link is shown in the top bar. They log out from `/profile`.

These redirections only guide the visitor. The protection is on the server: every `/api/admin` route requires a valid token (`jwt_auth`) and reads the role from the database (`admin_check`).

The first administrator is created by `seed.sql`, from `ADMIN_MAIL`, `ADMIN_NAME` and `ADMIN_PASSWORD_HASH` in `.env`. See the README for the commands. The interface cannot promote a user to administrator.

## 2. Using the page

- **List:** 20 users per page, most recent first.
- **Search:** by part of a name or email, up to 50 results.
- **Status filter:** All, Active or Blocked. It also applies to the search, and the number next to "Users" follows it.
- **Block:** a dialog asks for a message. "Block user" stays disabled until the message contains text (500 characters maximum). Cancel or Escape closes the dialog without blocking.
- **Unblock:** immediate, without a message.
- **View AREA:** opens a dialog with the user's AREA (name, Running or Stopped, services, last update, each node, and the saved definition) and their connected services with the expiry date of the access. Tokens are never shown, because the server never sends them.
- **Services:** below the users, one row per service with its number of running AREA, its status and the message. "Disable" opens a dialog that says how many AREA will stop; "Disable service" stays disabled until the message contains text (500 characters maximum). "Enable" is immediate.
- **Action history:** below the users, 20 actions per page, most recent first. Each row shows the date, the administrator, the action (Blocked, Unblocked, Disabled service or Enabled service), the target (user email or service name) and the message. It is refreshed after each block or unblock.

Administrators cannot block their own account, from the page or through the API.

## 3. Effect of blocking

A blocked user can no longer log in: the server answers `401` with "User is blocked". The account and its data are kept.

The user's running AREA are stopped at once. They do not restart by themselves after an unblock: the user must activate them again.

A user who is already logged in is not disconnected at once. Reloading the page ends the session, because the server refuses to issue a new token. Until then, the current token stays valid for up to one day.

## 4. Disabling a service

A service is one entry of `about.json`, such as `discord` or `soundcloud`. Disabling it applies to every user:

- Every running AREA that has a node of this service is stopped at once. The success message gives their number.
- Activating an AREA that uses it is refused: `POST /api/user/page-setup/{id}/activate` answers `409` with "Service discord is disabled by an administrator".
- Connecting it through OAuth is refused: `POST /api/services/connect/{service}` answers `409`.
- On `/services`, users see a "Disabled by an administrator" badge on the service instead of "Active". `GET /api/services` gives `"disabled": true` for it. `about.json` does not change.
- AREA definitions, OAuth connections and tokens are kept. Enabling the service again does not restart the AREA: each user must activate them again.

The list of disabled services is saved in the `disabled_services` table, and the server reloads it at startup, so a restart does not enable a service again.

## 5. API

All routes need the header `Authorization: Bearer <access_token>`.

| Route | Input | Success |
| --- | --- | --- |
| `GET /api/admin/users/count` | Query: `active` (optional) | `{ "value": 12 }` |
| `POST /api/admin/users/list` | `{ "begin": 0, "end": 20, "active": true }` | Array of users |
| `POST /api/admin/users/search` | `{ "search": "doe", "limit": 50, "active": false }` | Array of users |
| `PATCH /api/admin/switch_active/{id}` | `{ "message": "Spam" }`, required to block | `{ "message": "User blocked successfully" }` |
| `GET /api/admin/is_active/{id}` | None | `{ "value": true }` |
| `GET /api/admin/is_admin/{id}` | None | `{ "value": false }` |
| `GET /api/admin/actions/count` | None | `{ "value": 3 }` |
| `POST /api/admin/actions/list` | `{ "begin": 0, "end": 20 }` | Array of actions, most recent first |
| `GET /api/admin/services` | None | Array of services with their status |
| `PATCH /api/admin/services/{name}/switch` | `{ "message": "API down" }`, required to disable | `{ "message": "Service disabled successfully, 2 AREA stopped" }` |
| `GET /api/admin/users/{id}/areas` | None | The user's AREA and connected providers |

- `active` is optional everywhere: `true` for active users, `false` for blocked users, omitted for all.
- `begin` is included and `end` is excluded.
- `switch_active` reverses the current status: it blocks an active user and unblocks a blocked one. The message is trimmed and limited to 500 characters. It is optional to unblock.
- `services/{name}/switch` works the same way: it disables an enabled service and enables a disabled one. The message is required to disable.
- The change of status and its history entry are saved together: if one fails, neither is kept.

A user is returned without the password hash or any third-party token:

```json
{
  "id": "7b0c8a52-3c1e-4c55-9a53-0d7d6f0f2a11",
  "admin_level": false,
  "active": true,
  "mail": "jane@example.com",
  "name": "Jane Doe",
  "created_at": "2026-12-19T10:00:00Z"
}
```

A service from `GET /api/admin/services`. `running_areas` counts the AREA running now, and `disabled_at` and `message` are `null` when the service is enabled:

```json
{
  "name": "discord",
  "label": "Discord",
  "auth_required": true,
  "disabled": true,
  "disabled_at": "2026-12-28T10:00:00Z",
  "message": "Discord API down",
  "running_areas": 0
}
```

The answer of `GET /api/admin/users/{id}/areas`:

```json
{
  "areas": [
    {
      "id": "5a1c2d3e-4f50-4617-8293-a4b5c6d7e8f9",
      "name": "Discord to SoundCloud",
      "active": true,
      "services": ["discord", "soundcloud"],
      "config": { "nodes": [], "links": [] },
      "created_at": "2026-12-20T09:00:00Z",
      "updated_at": "2026-12-20T09:30:00Z"
    }
  ],
  "connections": [
    { "provider": "discord", "expires_at": "2027-01-04T09:00:00Z" }
  ]
}
```

`config` is the AREA as saved by the builder: nodes, their parameters and links. Third-party tokens are stored in `oauth_connections`, not in `config`. For connections, the route reads only the provider and the expiry date: `access_token`, `refresh_token` and `provider_user_id` are never read or returned. `active` says whether the AREA runs now on this server.

An action from the history:

```json
{
  "id": "0e5d7c1a-9b4f-4d8e-a1c2-5f6b7a8c9d0e",
  "admin_id": "2f1e0d9c-8b7a-4c6d-9e5f-4a3b2c1d0e9f",
  "admin_mail": "admin@example.com",
  "target_id": "7b0c8a52-3c1e-4c55-9a53-0d7d6f0f2a11",
  "target_mail": "jane@example.com",
  "target_service": null,
  "action": "block",
  "message": "Spam in shared AREA",
  "created_at": "2026-12-21T11:00:00Z"
}
```

`action` is `block`, `unblock`, `disable_service` or `enable_service`. For a user, `target_id` and `target_mail` are set and `target_service` is `null`. For a service, it is the other way round.

The emails are copied when the action is saved, so the history stays readable after an account is deleted: `admin_id` or `target_id` then becomes `null`. These copies are personal data kept on purpose, as an audit trail; they must appear in the `SEC-GDPR` data inventory.

| Error | Meaning |
| --- | --- |
| `400` | `begin` is negative, or `end` is not greater than `begin`; block or disable without a message; message over 500 characters; administrator blocking their own account |
| `401` | Missing or invalid token |
| `403` | The user is not an administrator |
| `404` | Unknown user or service, or session no longer in the database |

## 6. `ENG-ADMIN` progress

| Acceptance criterion | Status | Where to see it |
| --- | --- | --- |
| An administrator role protects the area, and a normal user is refused | Done | `/admin` and any `/api/admin` route with a normal account |
| Administrators can inspect and disable users; a disabled user can no longer authenticate | Done for new logins, and the user's AREA stop; an open session can last up to one day | `/admin`, then `/login` with the blocked account |
| Administrators can inspect and disable services, and AREA that depend on them stop | Done | "Services" on `/admin`, then activate an AREA using the disabled service |
| Administrators can inspect users' AREA without seeing third-party tokens | Done | "View AREA" on a user in `/admin`, or `GET /api/admin/users/{id}/areas` |
| Administrative actions are recorded with their author and time | Done for users and services | "Action history" on `/admin`, or `POST /api/admin/actions/list` |
| The area links to execution records when `SYS-OBS` is selected | Not applicable: `SYS-OBS` is not selected | |

Other known limits:

- An administrator can block another administrator.
- The history cannot be searched or filtered yet.
- A running AREA is known only by the server process that runs it. After a restart, no AREA runs until its user activates it again.

## 7. Demonstration

1. Log in as the administrator: the administration page opens.
2. Block a test account with a message, then select "Blocked": the account is listed.
3. In a private window, log in with that account: "User is blocked" is displayed.
4. Unblock the account and log in again: it works.
5. Look at "Action history": the block, with its message, and the unblock are listed with your email and the time.
6. With the normal account, open `/admin`: the dashboard opens instead.
7. Call `GET /api/admin/users/count` with the token of the normal account: the server answers `403`.
8. With a test account, activate an AREA that uses Discord. As the administrator, click "View AREA" on that account: the AREA is listed as Running, and no token appears.
9. On `/admin`, in "Services", disable Discord with the message "Test": the page says "1 AREA stopped". Click "View AREA" again: the AREA is Stopped.
10. With the test account, activate the AREA again: `409`, "Service discord is disabled by an administrator".
11. Click "Enable" on Discord. "Action history" shows both service actions.

## 8. Code

| File | Role |
| --- | --- |
| `web/src/pages/AdminPage.tsx` | Page, filters and blocking dialog |
| `web/src/pages/AdminServices.tsx` | Services table and disabling dialog |
| `web/src/pages/AdminUserAreas.tsx` | Dialog with a user's AREA and connected services |
| `web/src/pages/AdminHistory.tsx` | Action history table |
| `web/src/routing/RouteGuards.tsx` | `AdminRoute` and redirection after login |
| `backend/src/api/admin.rs` | Routes |
| `backend/src/api/helpers/mod.rs` | `admin_check` |
| `backend/src/queries/users.rs` | User queries |
| `backend/src/queries/admin_actions.rs` | History queries |
| `backend/src/queries/disabled_services.rs` | Disabled services queries |
| `backend/src/services/manager.rs` | Stops and refuses AREA that use a disabled service |
| `migrations/2026-12-21-120000-0000_admin_actions/` | `admin_actions` table |
| `migrations/2026-12-28-120000-0000_disabled_services/` | `disabled_services` table, service target in `admin_actions` |
