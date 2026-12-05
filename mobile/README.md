# Marazin mobile

Flutter app for approvers and owners (spec 7.5): sign in, see the month to date per business unit, and approve or reject requests waiting on you. It talks to the Rust app's REST API under `/api` with a bearer token.

| Screen | API |
| --- | --- |
| Sign in | `POST /api/tokens` (email, password, device name) |
| Dashboard | `GET /api/dashboard` |
| Approvals | `GET /api/approvals`, `POST /api/approvals/{id}/approve`, `POST /api/approvals/{id}/reject` |

The token and server address are kept in the phone's secure storage (Keychain on iOS, encrypted shared preferences on Android).

## Run

```sh
cd mobile
flutter pub get
flutter run --dart-define=API_BASE_URL=http://10.0.2.2:8000   # Android emulator to a local server
flutter test
```

`API_BASE_URL` only sets the default on the sign-in screen; the server field can be changed there. The built-in default `https://accounts.marazin.lk` is a placeholder until the production address is known.

## Not done yet

- **Push notifications.** The server already sends `ApprovalNeeded` pushes through a log driver, and `ApiClient.registerDevice` is ready. Turning it on needs a Firebase project: add `firebase_messaging`, the `google-services.json` and `GoogleService-Info.plist` files, and register the token after sign-in.
- Store signing, app icons and bundle ids for release (`lk.marazin.marazin_mobile` for now).
- Investor view (`GET /api/my/investments`) and report downloads.
