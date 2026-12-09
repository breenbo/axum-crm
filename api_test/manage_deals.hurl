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


GET http://127.0.0.1:8080/deals
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/deals?q=andes
Authorization: Bearer {{auth_token}}

GET http://127.0.0.1:8080/deals/4
Authorization: Bearer {{auth_token}}

POST http://127.0.0.1:8080/deals
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "new deal name",
  "amount": 456,
  "stage": "new",
  "customer_id": 1,
  "expected_close": "2027-02-20"
}
HTTP 201
[Captures]
deal_id: jsonpath "$.id"

#update the deal
PUT http://127.0.0.1:8080/deals/{{deal_id}}
Authorization: Bearer {{auth_token}}
Content-type: application/json
{
  "name": "updated deal name",
  "amount": 799,
  "stage": "won",
  "customer_id": 1,
  "expected_close": "2027-02-20"
}
HTTP 200

GET http://127.0.0.1:8080/deals/{{deal_id}}
Authorization: Bearer {{auth_token}}
HTTP 200


# missing mandatory email
POST http://127.0.0.1:8080/deals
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

DELETE http://127.0.0.1:8080/deals/{{deal_id}}
Authorization: Bearer {{auth_token}}
HTTP 204


DELETE http://127.0.0.1:8080/deals/999
Authorization: Bearer {{auth_token}}
HTTP 404
