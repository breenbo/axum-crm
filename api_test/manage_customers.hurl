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


GET http://127.0.0.1:8080/customers
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/customers?q=baltic
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/customers
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "customer name",
  "email": "email",
  "company": "company",
  "phone": "phone",
  "notes": "notes"
}
HTTP 201
[Captures]
customer_id: jsonpath "$.id"

#update the customer
PUT http://127.0.0.1:8080/customers/{{customer_id}}
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "customer name updated 2",
  "email": "email updated",
  "company": "company updated",
  "phone": "phone updated",
  "notes": "notes updated"
}
HTTP 200


DELETE http://127.0.0.1:8080/customers/{{customer_id}}
Authorization: Bearer {{auth_token}}
HTTP 204


DELETE http://127.0.0.1:8080/customers/999
Authorization: Bearer {{auth_token}}
HTTP 404
