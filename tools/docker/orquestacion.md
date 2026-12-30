# Orquestación: muchos contenedores

Compose funciona en **una** máquina. Si se apaga, se apaga todo. Un **orquestador** reparte
contenedores entre varias, repone los que caen y actualiza sin cortar el servicio.

## La idea: estado deseado

No dices «arranca este contenedor», sino «quiero **tres** copias de esto». El orquestador compara
sin parar lo que hay con lo que pediste y corrige la diferencia.

```text
deseado: 3   real: 3   → nada que hacer
deseado: 3   real: 2   → una máquina ha caído: crea otra copia
```

## Vocabulario de Kubernetes

| Pieza | Qué es |
|---|---|
| Nodo | una máquina |
| Pod | uno o varios contenedores que viven juntos |
| Deployment | cuántas copias quieres y cómo se actualizan |
| Service | una dirección fija delante de copias que van y vienen |
| Ingress | la entrada desde internet, con dominio y HTTPS |
| ConfigMap y Secret | la configuración |

## Un ejemplo

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: api
spec:
  replicas: 3
  selector:
    matchLabels: { app: api }
  template:
    metadata:
      labels: { app: api }
    spec:
      containers:
        - name: api
          image: ghcr.io/ada/tienda:1.4.2
          ports: [{ containerPort: 3000 }]
          resources:
            requests: { cpu: 100m, memory: 128Mi }
            limits: { memory: 256Mi }
          readinessProbe:
            httpGet: { path: /listo, port: 3000 }
          livenessProbe:
            httpGet: { path: /vivo, port: 3000 }
---
apiVersion: v1
kind: Service
metadata:
  name: api
spec:
  selector: { app: api }
  ports: [{ port: 80, targetPort: 3000 }]
```

- **`readinessProbe`**: ¿puede recibir tráfico? Si no, se le deja de enviar.
- **`livenessProbe`**: ¿sigue vivo? Si no, se reinicia. No debe depender de la base de datos: si
  esta cae, se reiniciarían todas las copias sin arreglar nada.

```text
kubectl apply -f api.yaml
kubectl get pods
kubectl set image deployment/api api=ghcr.io/ada/tienda:1.5.0
kubectl rollout undo deployment/api
```

La actualización sustituye las copias poco a poco: si las nuevas no llegan a estar listas, las
viejas siguen atendiendo.

## Practicar en tu equipo

`kind` o `k3d` crean un Kubernetes completo dentro de Docker en un par de minutos.

## ¿Lo necesitas?

| Situación | Suele bastar |
|---|---|
| Un proyecto, una máquina | Compose |
| Pocos servicios, sin equipo de infraestructura | un servicio gestionado (Cloud Run, ECS, Fly.io) |
| Decenas de servicios y varios equipos | Kubernetes, mejor gestionado |

Docker Swarm es una opción más sencilla que viene con Docker, aunque hoy se usa mucho menos.

## Error común

Empezar por Kubernetes. Añade redes, permisos, certificados y actualizaciones propias que alguien
tiene que mantener. Es una solución a problemas de tamaño; sin ellos, solo quedan sus costes.

Sigue con el [proyecto](proyecto.md).
