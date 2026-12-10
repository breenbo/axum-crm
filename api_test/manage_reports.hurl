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


GET http://127.0.0.1:8080/reports
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/reports?q=andes
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/reports/4
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/reports
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
    "title": "report title",
    "date_from": "2026-12-01",
    "date_to": "2026-12-09",
    "format": "csv"
}
HTTP 201
[Captures]
id: jsonpath "$.id"

#update the report
PUT http://127.0.0.1:8080/reports/{{id}}
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
    "title": "report title updated",
    "date_from": "2026-12-01",
    "date_to": "2026-12-09",
    "format": "csv"
}
HTTP 200

GET http://127.0.0.1:8080/reports/{{id}}
Authorization: Bearer {{auth_token}}
HTTP 200

DELETE http://127.0.0.1:8080/reports/{{id}}
Authorization: Bearer {{auth_token}}
HTTP 204


DELETE http://127.0.0.1:8080/deals/999
Authorization: Bearer {{auth_token}}
HTTP 404
