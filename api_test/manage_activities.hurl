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


GET http://127.0.0.1:8080/activities
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/activities?q=andes
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/activities/4
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/activities
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "title": "new title",
  "related_to": "related_to",
  "activity_type": "call",
  "status": "pending",
  "notes": "some notes",
  "due_at": "2026-12-29T14:31:55.685144Z"
}
HTTP 201
[Captures]
id: jsonpath "$.id"

#update the activity
PUT http://127.0.0.1:8080/activities/{{id}}
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "title": "updated title",
  "related_to": "updated",
  "activity_type": "call",
  "status": "pending",
  "notes": "some notes updated",
  "due_at": "2026-12-29T14:31:55.685144Z"
}
HTTP 200

GET http://127.0.0.1:8080/activities/{{id}}
Authorization: Bearer {{auth_token}}
HTTP 200

DELETE http://127.0.0.1:8080/activities/{{id}}
Authorization: Bearer {{auth_token}}
HTTP 204


DELETE http://127.0.0.1:8080/deals/999
Authorization: Bearer {{auth_token}}
HTTP 404
