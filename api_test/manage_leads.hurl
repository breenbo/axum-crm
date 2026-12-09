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


GET http://127.0.0.1:8080/leads
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/leads?q=other
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/leads
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "lead name",
  "email": "email",
  "company": "company",
  "phone": "phone",
  "stage": "new",
  "status": "active",
  "source": "website"
}
HTTP 201
[Captures]
lead_id: jsonpath "$.id"

#update the lead
PUT http://127.0.0.1:8080/leads/{{lead_id}}
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "new name",
  "email": "new email",
  "company" : "new company",
  "phone": "new phone",
  "stage": "contacted",
  "status": "inactive",
  "source": "website"
}
HTTP 200

GET http://127.0.0.1:8080/leads/{{lead_id}}
Authorization: Bearer {{auth_token}}
HTTP 200


# missing mandatory email
POST http://127.0.0.1:8080/leads
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "something else",
  "company" : "other company",
  "phone": "phone",
  "stage": "new",
  "status": "active",
  "source": "website"
}
HTTP 400

DELETE http://127.0.0.1:8080/leads/{{lead_id}}
Authorization: Bearer {{auth_token}}
HTTP 204


DELETE http://127.0.0.1:8080/leads/999
Authorization: Bearer {{auth_token}}
HTTP 404

#
# convert lead to customer
#
POST http://127.0.0.1:8080/leads
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "lead name",
  "company": "company",
  "email": "email",
  "phone": "phone",
  "stage": "new",
  "status": "active",
  "source": "website"
}
HTTP 201
[Captures]
lead_id: jsonpath "$.id"

POST http://127.0.0.1:8080/leads/{{lead_id}}/convert
Authorization: Bearer {{auth_token}}
