# run :HurlSetEnvFile ../.env
#
POST http://127.0.0.1:8080/login
Content-type: application/json
{
  "email":"{{ADMIN_EMAIL}}",
  "password":"{{ADMIN_PASSWORD}}"
}

HTTP 200
[Captures]
auth_token: jsonpath "$.token"


GET http://127.0.0.1:8080/me
Authorization: Bearer {{auth_token}}
