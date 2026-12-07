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


GET http://127.0.0.1:8080/users
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/users
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "email": "test@crm.local",
  "name": "test",
  "role": "member",
  "password": "test1_pass"
}

DELETE http://127.0.0.1:8080/users/2
Authorization: Bearer {{auth_token}}
HTTP 204
