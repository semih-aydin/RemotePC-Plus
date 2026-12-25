# App replay

Build: `'rust\app\target\release\RemotePCPlus.exe'`

Passed: 0/70

Fallback rate: not reported by this build

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 38 | `5a448331` | `header etag` | missing key |
| 32 | `ec2ca475` | `header content-security-policy` | missing key |
| 32 | `57b6a16e` | `header x-content-type-options` | missing key |
| 24 | `0da8054c` | `header content-type` | text |
| 22 | `6b521040` | `body` | text |
| 20 | `8caa558f` | `header content-type` | missing key |
| 20 | `12410df2` | `header allow` | extra key |
| 20 | `d62ae6e8` | `body` | lines missing |
| 10 | `847655ab` | `status` | 404→405 |
| 10 | `ea00dd59` | `status` | 400→405 |
| 2 | `66443383` | `header accept-ranges` | missing key |
| 2 | `9f91c5a6` | `header cache-control` | missing key |
| 2 | `a26a91c8` | `header last-modified` | missing key |
| 1 | `22e416fc` | `body $.allIps[].name` | value |
| 1 | `94af6769` | `body $.httpPort` | type |
| 1 | `59f5ef78` | `status` | 200→400 |
| 1 | `753f751b` | `body $.settings` | missing key |

## Failing cases

### get-admin-localhost

Arguments: `GET /admin`

at header accept-ranges (missing key)

header accept-ranges:

```diff
- bytes
(missing)
```

at header cache-control (missing key)

header cache-control:

```diff
- public, max-age=0
(missing)
```

at header content-type, line 1, column 10, char 9: expected "text/html⟨;⟩ charset=utf-8", got "text/html⟨⟩"

header content-type:

```diff
- text/html; charset=utf-8
+ text/html
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header last-modified (missing key)

header last-modified:

```diff
- [..]
(missing)
```

### get-info

Arguments: `GET /api/info`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at body $.allIps[0].name, char 0: expected "⟨W⟩i-Fi", got "⟨P⟩rimary"

body:

```diff
  ⋮
    "allIps": [
      {
        "address": "192.168.1.112",
-       "name": "Wi-Fi",
-       "score": 80
-     },
-     {
-       "address": "172.20.64.1",
-       "name": "vEthernet (WSL (Hyper-V firewall))",
-       "score": -45
+       "name": "Primary",
+       "score": 100
      }
    ],
    "appName": "RemotePC+",
    "clientsCount": 0,
    "context": {
      "context": "desktop",
-     "processName": "",
-     "windowTitle": ""
+     "processName": "antigravity",
+     "windowTitle": "App Analysis and Review -..."
    },
-   "hostname": "Semih",
+   "hostname": "SEMIH",
    "httpUrl": "http://192.168.1.112:57708",
    "httpsUrl": "https://192.168.1.112:5443",
    "localIp": "192.168.1.112",
  ⋮
        "wmplayer": "media"
      },
      "boundaryMagnetism": {
-       "breakthroughVelocity": 25,
+       "breakthroughVelocity": 25.0,
        "enabled": true,
        "resistance": 15
      },
  ⋮
```

### get-not-found

Arguments: `GET /nonexistent-route`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /nonexistent-route</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### get-ping

Arguments: `GET /api/ping`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at body $.httpPort (type), expected string, got number

body:

```diff
  {
    "app": "RemotePC+",
-   "httpPort": "[..]",
+   "httpPort": 57708,
    "httpsPort": 5443,
    "ip": "192.168.1.112",
    "ips": [
-     "192.168.1.112",
-     "172.20.64.1"
+     "192.168.1.112"
    ],
-   "name": "Semih",
-   "version": "2.3.0"
+   "name": "SEMIH",
+   "version": "3.0.0"
  }
```

### get-qr-http

Arguments: `GET '/api/qr?https=false'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### get-root

Arguments: `GET /`

at header accept-ranges (missing key)

header accept-ranges:

```diff
- bytes
(missing)
```

at header cache-control (missing key)

header cache-control:

```diff
- public, max-age=0
(missing)
```

at header content-type, line 1, column 10, char 9: expected "text/html⟨;⟩ charset=utf-8", got "text/html⟨⟩"

header content-type:

```diff
- text/html; charset=utf-8
+ text/html
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header last-modified (missing key)

header last-modified:

```diff
- [..]
(missing)
```

### get-telemetry

Arguments: `GET /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### post-settings-invalid-json

Arguments: `POST /api/settings`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### post-telemetry

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-001-get-rust-anything-missin

Arguments: `GET /rust-anything-missing`

This is the unknown-route trap: the original's framework 404 page. Answer a route the app does not have with the same page, or, if that page is not part of the contract, record with --error-bodies status-only.

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /rust-anything-missing</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-002-get-api

Arguments: `GET /api/h%C3%A9llo%20w%C3%B6rld`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/h%C3%A9llo%20w%C3%B6rld</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-003-get-api

Arguments: `GET /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-004-get-api

Arguments: `GET /api/%E6%97%A5%E6%9C%AC%E8%AA%9E`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%E6%97%A5%E6%9C%AC%E8%AA%9E</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-005-get-api

Arguments: `GET '/api/h%C3%A9llo%20w%C3%B6rld?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/h%C3%A9llo%20w%C3%B6rld</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-006-post-api

Arguments: `POST /api/h%C3%A9llo%20w%C3%B6rld`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 167 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/h%C3%A9llo%20w%C3%B6rld</pre>
- </body>
- </html>
```

### trap-007-post-api

Arguments: `POST /api/h%C3%A9llo%20w%C3%B6rld`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-008-get-api

Arguments: `GET /api/`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-009-get-api

Arguments: `GET /api/e%CC%81`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/e%CC%81</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-010-get-api

Arguments: `GET /api/%C4%B0stanbul`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%C4%B0stanbul</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-011-get-api

Arguments: `GET '/api/qr?https=h%C3%A9llo%20w%C3%B6rld'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-012-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-013-post-api

Arguments: `POST /api/settings`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-014-get-api

Arguments: `GET /api/stra%C3%9Fe`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/stra%C3%9Fe</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-015-get-api

Arguments: `GET /api/%C4%B1l%C4%B1k%20%C4%B1rmak`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%C4%B1l%C4%B1k%20%C4%B1rmak</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-016-get-api

Arguments: `GET /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-017-get-api

Arguments: `GET '/api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-018-post-api

Arguments: `POST /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 177 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs</pre>
- </body>
- </html>
```

### trap-019-post-api

Arguments: `POST /api/%F0%9F%91%8D%F0%9F%8F%BD%20thumbs`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-020-get-api

Arguments: `GET /api/a%C2%A0b`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/a%C2%A0b</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-021-get-api

Arguments: `GET '/api/qr?https=%F0%9F%91%8D%F0%9F%8F%BD%20thumbs'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-022-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-023-post-api

Arguments: `POST /api/settings`

at status (200→400)

status:

```diff
expected 200, got 400
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at body $.settings (missing key)

body:

```diff
  {
-   "settings": {
-     "appContextRules": {
-       "acrobat": "presentation",
-       "chrome": "browser",
-       "code": "code",
-       "devenv": "code",
-       "firefox": "browser",
-       "itunes": "media",
-       "keynote": "presentation",
-       "msedge": "browser",
-       "powerpnt": "presentation",
-       "spotify": "media",
-       "vlc": "media",
-       "wmplayer": "media"
-     },
-     "boundaryMagnetism": {
-       "breakthroughVelocity": 25,
-       "enabled": true,
-       "resistance": 15
-     },
-     "customMacros": [
-       {
-         "icon": "fa-copy",
-         "id": "copy",
-         "keys": [
-           "ctrl",
-           "c"
-         ],
-         "name": "Kopyala"
-       },
-       {
-         "icon": "fa-paste",
-         "id": "paste",
-         "keys": [
-           "ctrl",
-           "v"
-         ],
-         "name": "Yapistir"
-       },
-       {
-         "icon": "fa-undo",
-         "id": "undo",
-         "keys": [
-           "ctrl",
-           "z"
-         ],
-         "name": "Geri Al"
-       },
-       {
-         "icon": "fa-redo",
-         "id": "redo",
-         "keys": [
-           "ctrl",
-           "y"
-         ],
-         "name": "Yinele"
-       },
-       {
-         "icon": "fa-camera",
-         "id": "snip",
-         "keys": [
-           "win",
-           "shift",
-           "s"
-         ],
-         "name": "Ekran Alintisi"
-       },
-       {
-         "icon": "fa-th-large",
-         "id": "taskview",
-         "keys": [
-           "win",
-           "tab"
-         ],
-         "name": "Gorev Gorunumu"
-       },
-       {
-         "icon": "fa-desktop",
-         "id": "showdesktop",
-         "keys": [
-           "win",
-           "d"
-         ],
-         "name": "Masaustu"
-       },
-       {
-         "icon": "fa-lock",
-         "id": "lockpc",
-         "keys": [
-           "win",
-           "l"
-         ],
-         "name": "Bilgisayari Kilitle"
-       }
-     ],
-     "deadZone": 0.05,
-     "defaultDpi": 1.5,
-     "httpPort": 5000,
-     "httpsPort": 5443,
-     "perMonitorProfiles": {
-       "1": {
-         "acceleration": 1.2,
-         "dpi": 1.5,
-         "name": "Ana Monitor (1080p)"
-       },
-       "2": {
-         "acceleration": 1.5,
-         "dpi": 2.2,
-         "name": "Ikinci Monitor (4K/Side)"
-       }
-     },
-     "security": {
-       "pin": "1234",
-       "pinAuthEnabled": false
-     },
-     "velocityCurve": 1.8
-   },
-   "success": true
+   "code": "INVALID_JSON",
+   "error": "Gecersiz JSON govdesi",
+   "success": false
  }
```

### trap-024-get-api

Arguments: `GET '/api/%E6%97%A5%E6%9C%AC%E8%AA%9E?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%E6%97%A5%E6%9C%AC%E8%AA%9E</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-025-post-api

Arguments: `POST /api/%E6%97%A5%E6%9C%AC%E8%AA%9E`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 171 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/%E6%97%A5%E6%9C%AC%E8%AA%9E</pre>
- </body>
- </html>
```

### trap-026-post-api

Arguments: `POST /api/%E6%97%A5%E6%9C%AC%E8%AA%9E`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-027-get-api

Arguments: `GET '/api/qr?https=%E6%97%A5%E6%9C%AC%E8%AA%9E'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-028-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-029-post-api

Arguments: `POST /api/settings`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-030-get-api

Arguments: `GET '/api/?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-031-post-api

Arguments: `POST /api/`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 144 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/</pre>
- </body>
- </html>
```

### trap-032-post-api

Arguments: `POST /api/`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-033-get-api

Arguments: `GET '/api/qr?https='`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-034-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-035-post-api

Arguments: `POST /api/settings`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-036-get-api

Arguments: `GET '/api/e%CC%81?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/e%CC%81</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-037-post-api

Arguments: `POST /api/e%CC%81`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 151 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/e%CC%81</pre>
- </body>
- </html>
```

### trap-038-post-api

Arguments: `POST /api/e%CC%81`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-039-get-api

Arguments: `GET '/api/qr?https=e%CC%81'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-040-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-041-post-api

Arguments: `POST /api/%C4%B0stanbul`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-042-get-api

Arguments: `GET '/api/%C4%B0stanbul?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%C4%B0stanbul</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-043-post-api

Arguments: `POST /api/%C4%B0stanbul`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 157 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/%C4%B0stanbul</pre>
- </body>
- </html>
```

### trap-044-post-api

Arguments: `POST /api/stra%C3%9Fe`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-045-get-api

Arguments: `GET '/api/qr?https=%C4%B0stanbul'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-046-post-api

Arguments: `POST /api/telemetry`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-047-post-api

Arguments: `POST /api/%C4%B1l%C4%B1k%20%C4%B1rmak`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-048-get-api

Arguments: `GET '/api/stra%C3%9Fe?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/stra%C3%9Fe</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-049-post-api

Arguments: `POST /api/stra%C3%9Fe`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 155 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/stra%C3%9Fe</pre>
- </body>
- </html>
```

### trap-050-post-api

Arguments: `POST /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-051-get-api

Arguments: `GET '/api/qr?https=stra%C3%9Fe'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-052-post-api

Arguments: `POST /api/%C4%B1l%C4%B1k%20%C4%B1rmak`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 171 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/%C4%B1l%C4%B1k%20%C4%B1rmak</pre>
- </body>
- </html>
```

### trap-053-post-api

Arguments: `POST /api/a%C2%A0b`

at status (400→405)

status:

```diff
expected 400, got 405
```

at header content-type (missing key)

header content-type:

```diff
- application/json; charset=utf-8
(missing)
```

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 85 expected, 0 got

body:

```diff
- {
-   "code": "INVALID_JSON",
-   "error": "Gecersiz JSON govdesi",
-   "success": false
- }
```

### trap-054-get-api

Arguments: `GET '/api/%C4%B1l%C4%B1k%20%C4%B1rmak?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%C4%B1l%C4%B1k%20%C4%B1rmak</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-055-post-api

Arguments: `POST /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 207 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family</pre>
- </body>
- </html>
```

### trap-056-get-api

Arguments: `GET '/api/qr?https=%C4%B1l%C4%B1k%20%C4%B1rmak'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-057-post-api

Arguments: `POST /api/a%C2%A0b`

at status (404→405)

status:

```diff
expected 404, got 405
```

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type (missing key)

header content-type:

```diff
- text/html; charset=utf-8
(missing)
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at header allow (extra key)

header allow:

```diff
the original did not send it, the build sent `GET,HEAD`
```

at body (lines missing), line 1, length 152 expected, 0 got

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot POST /api/a%C2%A0b</pre>
- </body>
- </html>
```

### trap-058-get-api

Arguments: `GET '/api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-059-get-api

Arguments: `GET '/api/qr?https=%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%20family'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```

### trap-060-get-api

Arguments: `GET '/api/a%C2%A0b?https=false'`

at header content-security-policy (missing key)

header content-security-policy:

```diff
- default-src 'none'
(missing)
```

at header content-type, line 1, column 6, char 5: expected "text/⟨h⟩tml; charset=utf…", got "text/⟨p⟩lain; charset=ut…"

header content-type:

```diff
- text/html; charset=utf-8
+ text/plain; charset=utf-8
```

at header x-content-type-options (missing key)

header x-content-type-options:

```diff
- nosniff
(missing)
```

at body, line 1, column 1, char 0: expected "⟨<⟩!DOCTYPE html>", got "⟨N⟩ot Found"

body:

```diff
- <!DOCTYPE html>
- <html lang="en">
- <head>
- <meta charset="utf-8">
- <title>Error</title>
- </head>
- <body>
- <pre>Cannot GET /api/a%C2%A0b</pre>
- </body>
- </html>
+ Not Found
(trailing newline: expected true, got false)
```

### trap-061-get-api

Arguments: `GET '/api/qr?https=a%C2%A0b'`

at header etag (missing key)

header etag:

```diff
- [..]
(missing)
```
